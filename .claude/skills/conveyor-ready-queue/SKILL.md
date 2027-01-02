---
name: conveyor-ready-queue
description: Work the conveyor programme board's Status=Ready list — list the ready work packages (gh project item-list 2), order them by tranche/project and the WBS needs graph, verify the anchor issue, dependencies and duplicate work, claim the anchor and start delivery under ADR 0043/0044, and route refusals or an unready item. Use when starting a ready-queue worker session or dispatching conveyor-ready-worker.
---

# conveyor-ready-queue

The queue is the `Status=Ready` list on the programme board (`conveyor programme`, org project
#2). The authority for the work itself is [ADR 0044](../../../docs/decisions/0044-hierarchical-branch-merge-ci.md)
(one project = one PR, which lists its work packages), [ADR 0043](../../../docs/decisions/0043-work-package-pr-lineage.md)
(anchor issue `work-package` + `wp:<uuid>`; tasks are commits or nested issues), [docs/plans/work-package-pr-lineage.md](../../../docs/plans/work-package-pr-lineage.md),
[the project board layout](../../../docs/plans/project-board-layout.md) and
[docs/plans/03-DELIVERY.md](../../../docs/plans/03-DELIVERY.md). The order rule also reads ADR 0044
(tranche branch -> project branch -> work-package commits, or a `wp/<project-key>-<wp8>-<slug>` branch
that is merged into the project branch without a PR).

The worker card is `conveyor-ready-worker`; dispatch it for one queue item:
`dispatch conveyor-ready-worker`. The claim protocol is `issue-pickup`; the PR mechanics are
`issue-deliver`; the commit/push contract is `conveyor-git`; a hook refusal is `conveyor-refusals`.

## 1. List the queue

```bash
gh project item-list 2 --owner nonagenticai --query "status:Ready" --format json --limit 500
```

The full read with the item fields the worker needs:

```bash
gh project item-list 2 --owner nonagenticai --format json --limit 500 \
  --jq '.items[] | select(.status == "Ready") | {item: .id, number: .content.number, title: .content.title, type: .content.type, labels: .labels, project: .project, tranche: .tranche, wp: .["work package"], state: .state, url: .content.url}'
```

The conveyor MCP surface (`mcp__conveyor__*`) exposes no action for this GitHub Projects v2 board
#2 — its boards.get action is a conveyor card board, not the programme board; read the queue with
`gh project item-list`. Do not invent a board action.

An item is a **work-package anchor** only when it is an `Issue` (`content.type`), carries the
`work-package` label and a `wp:<uuid>` label, and its `work package` field is that uuid. A
non-work-package item (a `unit` issue, a draft) on the Ready list is a board-hygiene gap (owner
decision #4171): report it and skip it — never claim it.

An empty list is an answer: say so and stop. Never invent work.

## 2. Order rule (deterministic)

The programme record is the authority — `docs/plans/architecture/a3-remediation-plan.json` (or
the rendered snapshot `docs/design/data` when materialised). `scripts/ci/sequencing.py` loads it
(`python3 scripts/ci/sequencing.py docs/design/data` prints the `sequencing_state`: the active
tranche and whether the gate is in force). The order is derived, never chosen:

1. **Tranche** — when exactly one tranche is `authorised`/`in_review` it is the active tranche;
   only its projects may have work. Zero or several active tranches mean the sequencing gate is
   not in force: report `in_force: false` and order by tranche number, then project key — never
   bypass or edit the record (the A4 re-baseline owns the active tranche, #4176).
2. **Project within the tranche** — a project is admitted when its project-level `needs`
   prerequisites (`dependencies.edges` in the record) are complete; otherwise order by project
   key. A project with an accepted frozen scope baseline must have the work package listed in it.
3. **Work package within the project** — the `needs` graph is the only ordering authority: a work
   package is ready only when every `needs` prerequisite (`wbs_dependencies` edges, `from`
   depends on `to`; `scripts/ci/work_package_lineage.py:wp_needs_edges`) is `accepted`. The
   deterministic tie-break is position, then id.
4. Take the first ready item in that order. If it fails the readiness check in §3, report the
   gap and take the next one — never reorder the record for convenience.

## 3. Verify readiness and dependencies (before any branch)

One bounded read per item, in order:

```bash
gh issue view <anchor> --json number,state,labels,body,milestone
git ls-remote --heads origin "wp/<project-key>-<wp8>-*"   # wp8 = last 8 of the id; look for its first 8 too, older branches show those
git ls-remote --heads origin "issue/<anchor>-*"
gh pr list --state all --search "wp:<uuid>"
git log origin/main --grep "wp:<uuid>" --oneline -5
```

- **Anchor** — open, labels `work-package` + `wp:<uuid>` (the uuid from the `work package`
  field), not a `task` issue. A `task` issue never owns a branch or PR (`task_pr_forbidden`).
- **No duplicate work** — any hit on the branch/PR/log checks is `RESUME` naming the branch and
  PR; never create a parallel branch (`duplicate_work_package_pr`).
- **Dependencies** — read the anchor body's `## Programme` table and needs list; every `needs`
  prerequisite `wp:<uuid>` must be `accepted` in the record (`wbs_nodes[].status` in the A3
  plan / snapshot). An unmet need is not ready: report `BLOCKED` naming the waiting-on ids; do
  not claim.
- **Project admission** — the project is in the unique active tranche (when one is in force),
  listed in its accepted frozen scope baseline when one exists (`project_baselines` kind
  `scope`), and its project-level `needs` are complete.
- **Readiness contract** — a work-package anchor is not a `unit` issue: the four delivery
  artefacts (User story, Gherkin `@verify`, INVEST DoR, per-scenario DoD) live on the
  work-package PR body (ADR 0043), so `python3 scripts/ci/board.py --repo nonagenticai/conveyor
  --dor <anchor>` returns "not a unit issue" — that is neither a pass nor a gap. The anchor
  checks above are the readiness gate.
- **Too big** — if the work package cannot be delivered as one PR (independent deliverables that
  cannot merge together, or a task list beyond one PR's budget), return `NEEDS-SPLIT` naming the
  sub-tasks. Never split the anchor yourself.

## 4. Claim and start delivery

Follow `issue-pickup` for the claim and `conveyor-git` for the commit/push contract. Never work
in the shared root: a worktree only (`.worktrees/wp-<wp8>`).

```bash
git fetch origin
git worktree add -b wp/<project-key>-<wp8>-<slug> .worktrees/wp-<wp8> origin/main
# Until the gate-wiring lane (#3834/#4166) lands wp/** in the hooks (preflight is manual dispatch), the
# transitional branch issue/<anchor>-<slug> is accepted with wp:<uuid> on the anchor (CLAUDE.md).
git commit --allow-empty --signoff -m "claim: conveyor#<anchor> <slug> (nonce $(uuidgen))"
git push -u origin <branch>
git ls-remote --heads origin "refs/heads/<branch>"   # MUST equal git rev-parse HEAD
```

1. Write the `## Claim` block into the anchor body (branch, HEAD, session, updated,
   adopted-from) and update its HEAD on every push.
2. Move the board item `Status` from `Ready` to `In Progress`:
   ```bash
   gh project item-edit 2 --owner nonagenticai \
     --url "https://github.com/nonagenticai/conveyor/issues/<anchor>" \
     --field "Status" --value "In Progress"
   ```
3. Make the first slice/task commit on the branch (signed off, per `conveyor-git`); tasks are
   commits on this branch or nested `task` issues, never their own branch or PR.
4. When the `development_projects` row is used, load `delivery-unit` and charter once with
   `lane` = the work-package branch; a person decides every gate.
5. The claim ends here: the PR opens once, non-draft, only when `issue-verify` signs the head
   off (`issue-deliver`). Branch pushes trigger no compile run (`preflight.yml` is manual dispatch only).

## 5. Refusal and escalation routes

| Situation | Verdict / route |
|---|---|
| `needs` prerequisite not `accepted` | `BLOCKED` naming the waiting-on `wp:<uuid>` ids; leave the item on the board |
| anchor missing, closed, or not `work-package` + `wp:<uuid>` | `BLOCKED` naming the missing label/object; never claim |
| item is a `unit` issue or draft (not a work-package anchor) | board-hygiene gap (#4171): report and skip; never claim |
| `status:blocked` or `status:not-ready` on the anchor, or an open `Blocker:` line | `BLOCKED`; a stale block (every blocker closed) is released with `python3 scripts/ci/board.py --repo nonagenticai/conveyor` (apply mode) and the label re-read, then re-checked |
| existing branch or PR for the same `wp:<uuid>` | `RESUME` naming the branch and PR; work there, never a parallel branch |
| sequencing gate not in force (zero or several active tranches) | report `in_force: false` and the active-tranche state; do not bypass the record (#4176) |
| claim refused by a hook (`block-unready-claim`, `block-over-cap-lane`, `block-duplicate-pr`, `block-session-thrash`) | `conveyor-refusals` names the sanctioned route; the WIP cap is read from `scripts/ci/wip.py` (`LANE_CAP`) via `python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check <n>` — never a literal number |
| work package too big for one PR | `NEEDS-SPLIT` naming the sub-tasks |
| `git push` carries unfinished commits / non-fast-forward | `conveyor-git` failure table, or `dispatch conveyor-git-doctor`; never force-push, never `--no-verify` |

## Verify

```bash
test -f .claude/skills/conveyor-ready-queue/SKILL.md
gh project item-list 2 --owner nonagenticai --query "status:Ready" --format json --limit 500
python3 scripts/ci/sequencing.py docs/design/data
bash scripts/ci/tests/ready_qa_agents.sh readyqa.1
```
