# 03 — Delivery: one project = one PR (owner decision 2026-12-31; legacy one issue = one PR)

**Read this after `00-INDEX.md`, before you create a branch.** `CLAUDE.md` is the short form;
this file is the authority.

## Why

Measured 2026-11-11 on `nonagenticai/conveyor`:

- **0 issues**, 9 PRs in 3 days. #1/#2/#3 were closed as superseded; #5 (the first train)
  merged; #9 (the second train) is 92 commits / 196 files; #7/#8 are draft + conflicting and
  their head shas are ancestors of #9's branch.
- Last 200 CI runs: **54 completed — 32 cancelled, 18 failed, 3 succeeded**; 38.5 h wall,
  mean 42.8 min. Draft-PR churn and probe pushes dominate.
- 13 remote branches, 15 worktrees, 20 dirty/untracked files in the shared root checkout.

The unit of intent had no durable object. A branch is created after the decision, dies at merge,
and is invisible to the next session. The GitHub issue is the missing object: identity,
ownership, discussion, closing reference, search. The issue is the claim; the PR is the finish
line.

## The unit

## Project PR lineage — the rule from 2026-12-31

The lineage is programme → tranche → project (one PR) → work package → task (issue or commit). The
decision is ADR 0044 (`docs/decisions/0044-hierarchical-branch-merge-ci.md` § Amendment); the identity
of a work package is from ADR 0043 (`docs/decisions/0043-work-package-pr-lineage.md`).

**A project has one PR**, `project/<KEY>` → `tranche/<n>-<slug>`. It lists every work package of the
project. After it has merged, each package is accepted on that merge commit. The finished tranche then
goes into `main`.

- **One PR per project applies to projects with an end.** A standing project (operations) never closes and
  is not covered by this rule; its own merge rule is still to be decided. The checks do not know which
  project is standing: until that rule exists they judge its PR as an ordinary project PR, with the whole
  list and every scenario proven.
- **A work package has no PR of its own.** It lands on `project/<KEY>` as commits, one per task, slice or
  defect, or from a branch `wp/<project-key>-<wp8>-<slug>` that is merged into it and pushed. A new PR
  from a `wp/` branch is refused `package_pr_retired`. One opened before 2026-12-31T11:00:00Z may finish.
- **The full live `wp:<uuid>` identifies a package.** `wp8` in a branch name is its last 8
  characters (`work_package_lineage.short_id`): it finds a package and proves nothing. The first 8 are the
  time of creation, which most packages share. A branch from before 2026-12-31 that shows them keeps
  working only through the full id in its record: the PR body, a `wp:<uuid>` label or the closed anchor.
  When `wp8` fits more than one open anchor, the claim check asks for the full id in the branch name:
  `wp/<project-key>-<uuid>-<slug>`. Older branches and anchors can carry an id of
  the A3 plan. The engine does not know it, and the project PR is refused `package_id_replaced`.
- **Anchor issue.** The work package's anchor issue carries the `work-package` label and its
  `wp:<uuid>` label (the `wbs_node(kind='work_package')` id from `docs/design/data/msp.json`,
  never invented). It carries the claim, the discussion, the task nesting and the scenarios of the
  package. The project PR names it (`Closes #<anchor>`), and the tranche PR closes it.
- **Task = issue or commit, never a branch or PR.** A task issue carries the `task` label and
  `wp:<uuid>`, is nested under the anchor (native sub-issue) and lands as a commit on the
  work-package branch; the project PR body names it with `Closes #<task>`. A task never gets its
  own branch or PR — refused `task_pr_forbidden`.
- **A second PR** for a project whose PR is open, or for a `wp:<uuid>` whose work is delivered, is refused
  `duplicate_work_package_pr`. After the merge, the same work may have another PR only when that PR closes
  an open issue the merged one did not close.
- **Claim check and hooks (hook-gate-wiring lane, issue #4166).** The claim check is
  `python3 scripts/ci/work_package_claim.py --repo nonagenticai/conveyor --ref <branch>` (exit 0
  ready); `block-unready-claim.py` runs it on a `wp/` branch creation, `block-over-cap-lane.py`
  counts the branch as a lane, `board.yml` runs `board.py --branch-claim` on the create event and
  `block-unissued-pr.py` refuses a new PR from a `wp/` head.
- **Project = GitHub Project.** One Projects v2 board per conveyor project, projected from the
  record + GitHub facts (`scripts/ci/work_package_lineage.py:project_board`); the board is
  observable and derived, never closure or status authority.
- **CI budget per project PR and per tranche PR:** one `ci-public` `pull_request` run (+
  `merge_group` for the tranche→main roll-up) + at most one fix run after a red. Task commits are pushed before the PR
  opens (branch pushes run no compile CI; `preflight.yml` is manual workflow_dispatch only); the
  PR opens once when `scripts/ci/gate-affected.sh` is green.
- **No other branch form reaches `main`.** An `issue/<anchor>-<slug>` branch does so only as an urgent
  repair (§ Which branch may target main). Other work on one moves to its `project/<KEY>` branch. The
  resolver is `scripts/ci/work_package_lineage.py`; its harness is `scripts/ci/tests/work_package_lineage.sh`.

**Older lanes have no exemption for `main`.** Since 2026-12-31, 00:00 Dutch time, the time of the check
counts and not the age of the work: an `issue/<n>-<slug>` branch or a batch from before moves to its
`project/<KEY>` branch, or is an urgent repair. The hooks (`block-unready-claim.py`,
`block-over-cap-lane.py`), `board.yml` and `board.py --branch-claim` accept `wp/` branches;
`block-unissued-pr.py` refuses a new PR from one.

**One issue = one deliverable = one branch = exactly one PR.** *(Only for an urgent repair, and for
reading older PRs; other work uses the project lineage above.)*

**Integration branch policy — the ADR 0044 hierarchy (accepted 2026-12-29; D4).** From 2026-12-27
(`docs/decisions/0044-hierarchical-branch-merge-ci.md`,
`docs/plans/hierarchical-branch-merge-ci.md`) the integration tree is:

```
main  <-  tranche/<n>-<slug>  <-  project/<KEY>  <-  wp/<project-key>-<wp8>-<slug>  <-  task commits
```

**A finished project goes live only when its whole tranche closes.** `ci-public.yml` pushes an image only
from `main` (step "push to ghcr.io (main only)" and job `publish-service-images`), and a project PR ends in
its tranche. An urgent repair is the only other way to `main`.

**Not checked yet:** a tranche PR does not refuse when a package in it needs a package of another tranche whose
result is not on `main`. Until the early-delivery unit adds that check, the reviewer of the tranche PR looks at it.

- **Branch shapes.** `tranche/<n>-<slug>` is a long-living branch cut from `main`;
  `project/<KEY>` is a long-living branch cut from its tranche branch;
  `wp/<project-key>-<wp8>-<slug>` is a work-package branch that is merged into
  `project/<KEY>` without a PR; a task is a commit (or nested `task` issue) on the
  work-package branch, never a branch or PR (`task_branch_forbidden`, `task_pr_forbidden`).
- **PRs.** A project PR `project/<KEY>` → `tranche/<n>-<slug>` carries `Rolls-up: project <KEY>`, names
  the anchor of each package (`Closes #<anchor>`) and its tasks (`Closes #<task>`), and lists the
  packages (§ The PR). A tranche PR `tranche/<n>-<slug>` → `main` carries `Rolls-up: tranche <n>`
  and `Closes #<n>` for every issue its projects named. A
  wrong base is refused `wrong_base`, a missing or mismatched marker `rollup_marker_missing`.
- **Roll-up ladder.** A project branch merges into its tranche branch only when its PR lists every work
  package in scope (the accepted scope baseline when present, else all its WBS work packages) and every
  listed scenario ran and passed at the PR head (`package_missing`, `package_list_empty`,
  `rollup_scenario_unproven`, `project_no_work_packages`); a tranche branch
  merges into `main` only when every package of every project is `accepted` and every
  `depends_on_tranches` prerequisite is complete (`tranche_incomplete`,
  `tranche_dependency_open`). `scripts/ci/branch_model.py:rollup_verdict` is the resolver.
- **Order.** The programme record's `needs` edges fix the order: within a project a work package
  is ready only when every `needs` prerequisite is `accepted`; a project is admitted only in the
  unique active tranche (when one is in force) with its project-level `needs` complete; a tranche
  waits on its `depends_on_tranches`. `branch_model.py:order_verdict` prints ready/blocked and the
  deterministic topological order.
- **Per-level CI budget.** Branch pushes (including `wp/**`, `issue/**`, `lane/**`, `slice/**`)
  run no compile CI (`preflight.yml` is manual workflow_dispatch only, owner direction
  2027-01-02). An ordinary work-package PR runs
  the static-only `pr-static.yml`; a project integration PR runs one `ci-public` `pull_request`
  suite, with no merge queue, strict up-to-date and squash merge. A `sync/<n>-main` PR runs the
  same suite and is merged with a merge commit. A tranche→main PR runs one `pull_request` suite
  plus the main merge queue (HEADGREEN/build-1) and one push-to-main validation. `project/**` and
  `tranche/**` have no push CI.
- **Roll-up branch creation.** Creating `project/<KEY>` or `tranche/<n>-<slug>` is a roll-up
  action, not a unit claim: admitted when the record says the project/tranche is active or the
  branch exists, and excluded from the WIP lane count. The `project/**` and `tranche/**` rulesets
  are created by an ops step at the A4 boundary (settled 2026-12-29).

### Which branch may target main

From 31 December 2026, 00:00 Dutch time, only finished tranches reach `main` (owner decision of
2026-12-30). `scripts/ci/pr_route.py` decides it (#4612): in the required `pr-contract` job, and again
in `checks` when the merge queue runs. It reads the live pull request, so a PR opened through an MCP
tool meets the same rule as one opened with `gh`.

| Head | Admitted to `main` when | Refused as |
|---|---|---|
| `tranche/<n>-<slug>` | it carries `Rolls-up: tranche <n>` and the tranche is complete; it is a branch of this repository; its name is the tranche's name in the record (`Tranche 0` → `tranche/0-tranche-0`); each commit that `main` lacks comes from a merged project PR of this tranche or a merged `sync/<n>-main` (`tranche_commits.py`) | `rollup_marker_missing`, `tranche_incomplete`, `tranche_fork_forbidden`, `tranche_name_wrong`, `tranche_stray_commit`, `tranche_foreign_project` |
| `issue/<n>-<slug>` | until that moment; after it, as an urgent fix, or once for the work that `scripts/ci/route_once.json` names, until the date in that file, when the body says `Reviewed-head: <full head commit id>` and `Reviewed-by: <agent role>, session <id>` | `tranche_route_only` |
| `fix/<slug>` | it comes from the fork of a person who cannot write to this repository, or it is an urgent fix | `fix_branch_reserved` |
| `publish/design-*` | never. The console's `publish.design` job makes it, but the pack is a build output that `publish-pack.yml` publishes from `main` | `publish_branch_retired` |
| `automation/`, `dependabot/` | the bot that owns the prefix opened it. The route admits a registry refresh, but it changes only documentation, so `pr_contract.py` still refuses it (#4575) | `automation_head_forbidden`, `docs_only_pr` |

- **The one-time list** (`scripts/ci/route_once.json`, owner decision of 2027-01-01). It waives two rules for the work it
  names, and nothing else: the branch rule, and one PR per project. Listed work neither counts as its project's PR nor
  waits for it. The PR comes from `issue/<listed number>-<slug>` in this repository and closes exactly the issues of its
  entry; a second open PR for the same entry is refused, and a merged entry is used up. The end date is compared with
  the moment of the check, in the PR and again in the queue. CI does not check the conditions of an entry; the reviewer
  does. Adding an entry is a change of that file only.
- **The time of the check counts, not the age of the work.** The start is `ROUTE_SINCE` in
  `scripts/ci/pr_facts.py`. A branch, an issue or a PR from before it gets no exception. Work that has
  not merged by then moves to its `project/<KEY>` branch.
- **The merge queue judges again.** An earlier green run of the PR does not count. The queue puts one PR
  on `main` at a time. The step, in `checks`, judges every PR between `main` and the commit under test:
  - A PR whose step ran before midnight and was green still merges, when the other required checks of
    that run are green too. `walk-gate` is one of them and can end after `checks`.
  - A PR whose step runs at or after midnight is refused, also when it entered the queue before. The
    PR leaves the queue, and the PRs behind it are built again without it.
  - A queue run takes 22 to 28 minutes and the queue builds one PR at a time. A PR that must land on
    the last day needs its queue run to start by about 23:25.
  - Facts that cannot be read refuse the PR. Before midnight the step only reports.
- **Urgent repair.** The PR body states `Urgent-fix: <reason>` on its own line, and so does an issue the PR
  closes. It is for a repair of something that is broken in live conveyor, never for a new feature. Such a repair
  may go to `main` on its own when all four conditions hold (owner decision of 2026-12-31):
  1. it solves one problem;
  2. an independent reviewer agrees at the exact head;
  3. all checks are green;
  4. the way to undo it is written down.

  The PR body shows the second and the fourth, and `pr-contract` refuses it otherwise:

  ```markdown
  Closes #<n>
  Urgent-fix: <the same reason as in the issue>
  Made-by: <agent role or name>, session <id>
  Urgent-review: <full commit id of the head> <link to the reviewer's comment>

  ## Undo
  <how to take it back, one sentence at least>
  ```

  The reviewer writes a comment of its own on the issue or the PR, or a review of that commit, with these
  three lines:

  ```markdown
  Urgent-review: agreed <the same full commit id>
  Reviewed-by: <agent role>, session <id>
  Checked: <what was checked, in one line>
  ```

  A push makes the agreement void: it needs a new one for the new head. Before the PR exists, the comment
  goes on the issue. An approval without these lines does not count either.

  **Who may agree** (`pr_facts.py`, `standing`): a person whom GitHub gives write access to this repository,
  and the app that the sessions of this repository write with, recognised by the ids GitHub gave it. Every other
  bot or app, `github-actions[bot]` included, and every account from outside is refused. `author_association`
  decides nothing: GitHub calls the owner a `CONTRIBUTOR`, like anybody with one merged PR.

  **The maker cannot agree.** `Made-by:` names the session that made the repair, one line for each. The
  agreement of a session named there is refused, and so is that of the person whose account opened the PR.
  Somebody who works without an agent writes `session none`; the app of the sessions may not.

  **Further independence is not checked.** All sessions share one login, so CI cannot see whether a named role
  or session is true. Nor does it check that the PR solves one problem. The log and each refusal say so.

  Such a repair waits for no open project PR, no tranche and no package before it. The rest holds: its work
  package exists and is in the approved scope, and the contract of the issue applies. The project PR still
  lists that package. Only `issue/<n>-<slug>` and `fix/<slug>` to `main` qualify, never `wp/`, `project/` or
  `tranche/`. The log names the author, the issue, the reason, the reviewer, the commit and what was waived.
- **A `fix/` branch in this repository is refused**, whoever opened it.
- **A batch reaches `main` as a tranche roll-up**:
  1. Take in newer work one level at a time, never `main` directly into a project or a package:
     - **Only the tranche takes in `main`**, through a normal PR `sync/<n>-main` → `tranche/<n>-<slug>`,
       merged with a merge commit: `gh pr merge <n> --merge`. The rules on `tranche/**` allow that. It may
       carry only commits of `main`; `sync_main.py` refuses any other commit or change and prints the
       files that a person merged by hand (ADR 0044). A PR from `main` itself is refused `head_is_main`.
     - **A project takes in only its tranche**, and does so again after another project has entered the
       tranche, because its PR must be up to date. The rules on `project/**` allow the push.
     - **A package takes in only its project.**

     Use a fast-forward when the branch has no commits of its own, otherwise a merge commit. A squash or
     a cherry-pick does not count: the branch stays behind, and its next PR shows the other changes as
     its own.
  2. Land every work package on `project/<KEY>`: the package branch takes in the project, that exact
     commit is tested, and the project moves forward to the same commit. So nothing untested enters the
     project. Then open its one PR, `project/<KEY>` →
     `tranche/<n>-<slug>`, with `Rolls-up: project <KEY>`, `Closes #<n>` and a `## #<n>` part for each
     issue, and the list of packages. Refresh and publish the record, run the checks again, and
     squash-merge it when it is green. `package_missing` names each package that is not listed. A
     cancelled package leaves the scope by a change request and a new approved scope baseline.
  3. Write the evidence with `rollup_scenarios.py receipt` and accept each package in the programme
     record on that merge commit. Then publish the record again.
  4. Open one PR `tranche/<n>-<slug>` → `main` with `Rolls-up: tranche <n>`. Repeat `Closes #<n>`
     for every issue that its projects named, without their parts: GitHub closes an issue only from a PR
     into `main`. A missing one is refused `tranche_issue_left_open`, and the message prints the lines to
     add. Enqueue it with
     `gh pr merge <n> --auto`. Every project of the tranche must be complete (`tranche_incomplete`),
     so a part of a tranche cannot reach `main` this way.
     The checks read every commit, file and closed issue, also past GitHub's page limits. GitHub keeps
     one limit of its own: a PR body holds 65,536 characters. *Manual step:* agree a larger
     tranche with a maintainer before its PR opens.
- **Two open PRs never deliver one work package or one project.** Each is refused
  `duplicate_work_package_pr`, and the message names the other PR. Combine them: move the work to one
  branch.
- **An old `issue/<n>-<slug>` PR can block the new way.** A PR counts for a project through its body,
  its labels and the labels of the issues it closes. From 31 December an open one can no longer reach
  `main`, but as long as it is open it makes the PR of its project fail with
  `duplicate_work_package_pr`. Its work package is not accepted
  either while the PR names the `wp:<uuid>`. Move the work to `project/<KEY>` and close the old PR
  first.
- **A project PR reads its scope, and a tranche PR its accepted packages, in the newest published
  record**, not in the snapshot the branch pins (`docs/evidence/design-pack-snapshot-pin.json`).
  `scripts/ci/live_record.py` refuses a record that `publish-pack.yml` did not publish from `main`, one
  with other hashes than its manifest, and one it cannot read; `rollup_scenarios.py` refuses a record
  from before the last push to the project branch or its newest package anchor (`record_out_of_date`), or from before a merge that the tranche
  counts. A push to `main` publishes the data that is there; it does not refresh them. So refresh the
  data (`docs/design/scripts/publish-data.sh`), let the publisher run, then run the checks again. Every other check keeps the pinned snapshot, and a branch may pin a newer one
  than `main` does. A package PR from before the change for a project that the pinned snapshot does not know is refused
  `unknown_project`.
- "batch" in a branch name exempts a docs-only PR only when the PR closes at
  least two issues.

- The issue exists before any branch. No issue → no branch → no work. This binds the repository's
  own **agent sessions** absolutely. An **outside contributor** may open a `fix/<slug>`
  pull request from a fork without a unit issue for a **behaviour-preserving** small fix — a typo, a broken
  link, a comment, a docs clarification, or a test of existing behaviour; a change that alters
  behaviour still needs a unit issue. The guide is
  [`CONTRIBUTING.md` § Small fixes](../../CONTRIBUTING.md#small-fixes-go-straight-to-a-pull-request).
- A branch lives only as long as one deliverable. It is not a multi-day train.
- A slice is a session's chunk of one issue. Slices are commits on the issue branch; they never
  get their own PR.
- ⭐ **Until the spec is complete: one plan = one issue.** A whole `S##` slice plan's remaining
  work is one issue, one branch and one PR — not one issue per work package. **Issue size is the
  lever**: larger issues mean fewer PRs, fewer CI runs and fewer merge points. A plan-sized PR is
  the deliberate trade until the spec is complete.
- ⭐ **The written exception (owner decision, 2026-11-11):** the four plans that are multi-session
  by shape are split into 2–5 file-disjoint siblings each — #16 (S12, by screen group), #18 (S14,
  docs rewrite vs deployment), #22 (S18, code vs live receipt), #23 (S19, accounting vs Tier-3
  auditor). Each parent links its siblings, and the parent keeps the dependency-bearing part so
  inbound `blocked-by` edges stay valid. No other plan is split.
- Splitting is the exception, not the default. Split only when a plan contains genuinely
  independent deliverables that cannot merge together (different acceptance, different
  deployment gate), and then **at most 5**, with the reason in each issue. Never split "step 1 /
  step 2" of the same change.
- ⭐ **A delivery work package is the unit of delivery (owner direction, 2026-12-01).** A bounded
  group of 2–10 related former units is **one work package issue, one lane and one PR**, merged
  only when the package is complete. The absorbed units are checklist items and commits on the
  lane; they never get their own branch or PR. The PR body carries `Closes #<parent>` and one
  `Closes #<unit>` line per absorbed unit, so every one closes on the merge. A live governance act
  that cannot share a PR is the one exception; a defect found mid-flight is another commit on the
  lane. This is the owner's project/work-package branch model; it is **not** a WBS `wp:<uuid>`
  work package, which stays a plan node.
- ⭐ **Project = one PR (owner decision 2026-12-31, ADR 0044).** For new work each WBS `work_package`
  node has an anchor issue (`work-package` + `wp:<uuid>`) and lands on its `project/<KEY>` branch without
  a PR of its own. The one PR of the project, into its tranche, lists the packages (§ Project PR lineage,
  § Integration branch policy). Tasks are commits or nested `task`
  issues on that single integration branch (`docs/decisions/0043-work-package-pr-lineage.md`,
  `docs/plans/work-package-pr-lineage.md`). The 2026-12-01 issue-shaped delivery work package
  above and the one-issue rule in this section remain the legacy protocol for in-flight
  pre-2026-12-27 lanes only.

**One rule covers both.** The unit of delivery is the issue of record: a single unit, or a work
package of 2–10 former units. In both cases it is one lane and exactly one PR; anything absorbed —
a former unit, a slice, a defect found mid-flight — is a checklist item or a commit on that lane
and never gets its own branch or PR. The PR body carries `Closes #<issue>` and one `Closes #<unit>`
line per absorbed unit. "One plan = one issue" is the same rule at plan granularity, and
`07-BDD-DELIVERY.md` states the unit-level contract the record enforces.
- ⭐ **The queue does not regenerate (owner direction, 2026-12-01).** A new audit finding, kata or
  plan remainder joins an open work package or a register row; it never opens a new unit. A
  standalone unit is opened only when no package fits, and the reason is written in the issue:
  every `unit` issue created on/after 2026-12-23 carries a `Package` row —
  `Package: #<n>` naming the open unit/work package it joins, or
  `Package: none — <reason>` when none fits. `board.py --contract` refuses a missing declaration
  and refuses `none` when the new body's declared deliverable scope overlaps an open unit's scope,
  naming that unit to join. Scope is the Code/Test/Workflow/Script/Hook/Template/Migration/Seed/
  Config/Harness/Tool rows of the `## References` table, minus markdown documents and the shared
  automation roots (`.github/`, `.claude/`, `.githooks/`, `.ci/`, `docs/`) and the shared gate
  runner entry points (`scripts/ci/gate.sh`, `scripts/ci/gate-affected.sh`,
  `scripts/ci/preflight-affected-tests.sh`) every unit cites —
  the contract doc and the gate command are references, not scope (conveyor#3564). The measured
  failure this prevents: 237 units created against 244 closed in the seven days to 2026-12-01 —
  the queue at equilibrium, not draining.
- ⭐ **The programme issue carries rollups, not units (owner direction, 2026-12-02).** #784's
  direct sub-issues are a small set of `rollup` issues — the tranche rollups (`T0`–`T13`), the
  GEMBA-WALK rollup, the asset-authoring register rollup and the programme rollup. Every unit is a
  native sub-issue of exactly one rollup, never of #784 directly; a register row
  (`docs/plans/asset-authoring.md`) links to the asset-authoring rollup, one unit per project. A
  new rollup is created only when a tranche or a register has no home. `issue-create` resolves the
  rollup by its labels and links with the typed `-F sub_issue_id`; `issue-sweep` reports a unit
  without a rollup parent and a rollup over 90 sub-issues. Measured 2026-12-02: the "100 cap" that
  had blocked the link was a `gh api -f` string-versus-integer 422, not a cap.
- Prefer file-disjoint issues: `block-duplicate-pr.py` denies a PR that overlaps ≥2 files with a
  recent PR. Overlapping issues are sequenced with `status:blocked`, never run in parallel.

**Adoption — the record for a delivery that merged without an issue** (owner decision, 2026-11-27,
#869). A merged delivery is recorded, never exempted. The record is a retro unit issue whose
`Adopted-from` names the merged PR, plus an entry in `scripts/proof/adopted.json` pairing that PR
with the issue; the collector reads the entry as the PR's closing reference
(`pull.closing_reference/v1`). An adoption changes no code and rewrites no history: the merged PR,
its body and its checks stay as they were. An exemption class is not a record and is not used.

## Issue content contract — DoR, acceptance criteria, DoD

Every unit issue is a durable brief: a session that has never seen the plan must be able to decide
from the issue alone whether it is ready to claim, what "done" means, and what it waits on. The
shape is `.github/ISSUE_TEMPLATE/unit.md`; the rules are:

- **Baseline.** State `main@<sha>` — with the date measured and the blob shas of the cited plan and
  audit files. The #9 train merged on 2026-11-11; a `#9@<sha>` reference in an older issue is
  historical and its parts are re-checked on merged main. A claim without a baseline is not ready.
- **Programme context.** Every unit created on or after 2026-11-18 carries a `## Programme`
  section: the `Tranche` it is authorised under, the `Brief` that governs it, the
  `ADM phase/plateau` where it changes the architecture, and the `Benefits` its output is mapped
  to. A field names a live row/document or the issue that creates it (`pending #N`). A placeholder
  `—` — even with a trailing annotation (`— (no architecture change)`) — is not a value for units
  created on or after **2026-12-22** (conveyor#3285): a field the unit genuinely does not carry
  declares `none` with its reason (`none (no architecture change)`). The rule is
  **forward-only**: an issue created before the change gains the section at its next claim, in the
  same edit as the `## Claim` block, an issue created before 2026-12-22 keeps the placeholder
  reading it was authored under, and an existing body is never made unready retroactively.
  Because the buildout is delivered under MSP and TOGAF, not merely documented by them, the
  end-of-tranche review reads these fields from the issue ledger. A numeric `Tranche` resolves
  against the programme's tranche rows: a missing row, a state other than `authorised` or `closed`,
  no authorisation record, or a missing review refuses the issue by tranche number and state
  (conveyor#3328), so a unit cannot be ready under an unauthorised tranche. The authorisation
  record is the row's `authorised_at`, or for a closed legacy tranche that predates the column
  (`authorised_at: null`, live tranches 0 and 14) the snapshot reconciliation's explicit
  `authorised: true` with a recorded review decision; such a legacy row is never given a
  fabricated `authorised_at`. A `review_missing` reconciliation flag does not refuse a tranche
  whose `authorisation_review_id` names a `continue` review of the tranche itself or of the
  previous tranche in the same programme — the store's engine rule
  (`assert_project_tranche_authorised_tx`); an unlinked `review_missing` flag still refuses.
- **References.** Every spec/plan/audit/code/test reference is a path that resolves at the ref it
  names, or an issue number that resolves. Cite `path:symbol`; line numbers only when re-verified at
  the baseline. A path the issue must create is marked `to create`.
- **User story.** Exactly one per unit: `As a <role>, I want <capability>, so that <value>`. All
  three clauses are non-blank; the role is a live actor, and the value is the observable benefit or
  the named gap the work removes, never a restatement of the implementation. The parts below are the
  unit's acceptance groups.
- **Parts.** One part per plan Deliverable/Build-order item or audit `W`/`V` id. Each part states its
  measured state — **DONE / PARTIAL / ABSENT / CARRIED-BY-#9** — with evidence, and carries at least
  one Gherkin scenario: a `Scenario:` block with `Given`/`When`/`Then` and a `@verify=<id>` tag.
- **INVEST.** The `## Definition of ready` names each of the six tests with the unit's own evidence —
  the files, the typed dependency, the benefit, the measured baseline — not the template's
  restatement: **Independent** (lands without another unit's files), **Negotiable** (outcome fixed,
  implementation settled at delivery), **Valuable** (maps to a benefit or removes a named gap),
  **Estimable** (baseline and files named), **Small** (one work package or unit, one PR), **Testable** (every
  scenario carries `@verify` and a `Verify:` whose command names a repository artifact the pipeline
  executes — a `path::test` or `cargo test --test <target>` node, a `scripts/ci/tests/*.sh` harness, a
  named repository script, or a `live:`/`Produced:` outcome on a unit that declares its
  `acceptance-blocked-by`; inline shell, a prose sentence and a path outside the repository are not
  Testable). A unit that fails a test is split or re-scoped before
  the claim; `board.py --dor` refuses a unit created on/after 2026-11-28 whose DoR does not name all
  six, and the route rule adds its own clause for units created on/after 2026-12-15
  (conveyor#2512).
- **Acceptance-based DoD.** The `## Definition of done` table has one row per scenario, keyed by the
  scenario's `@verify` id, each naming the evidence and the `Verify:` that passed at the PR head. A
  prose checklist is not the DoD. The project-level counterpart is the `definition-of-ready` and
  `definition-of-done` output in `seed/output-standard.json`; this contract is the unit-level
  instance of it.
- **BDD acceptance.** The block is Gherkin — `Feature:` and `Scenario:` with `Given`/`When`/`Then` —
  and each scenario carries a `@verify=<id>` tag (a tag cannot contain spaces, so the id names the
  scenario, never the command). The `Verify:` line carries the command: an exact command or
  `path::test`. A scenario without an observable outcome or a verification is not acceptance; "works
  correctly" is not a criterion. A deployment-gated scenario says so and names its gate.
- **Forward-only.** The user story, the Gherkin acceptance and the per-scenario DoD apply to units
  created on/after the **contract baseline, 2026-11-28** (`07-BDD-DELIVERY.md` § The standard),
  except #930, which predates the merge; an existing unit gains the shape at its next claim, in the
  same edit as the `## Claim` block. The corpus names the same date; there is no second baseline.
- **Dependencies — four relations, never one.** `blocked-by` (cannot start), `acceptance-blocked-by`
  (build now, the live scenario waits), `blocks`, `related`. Each edge cites its source (plan
  `depends_on`, the `00-INDEX.md` row, a quoted plan precondition, the audit's order). Blockers are
  **issues**, never PRs; deployment is #18. Only a `blocked-by` sets
  `status:blocked`; an `acceptance-blocked-by` never freezes construction.
- **No duplication.** At most one paraphrased sentence per part, then the link. The issue is a brief,
  not a copy of the plan.

**Definition of ready** — the claim gate: baseline and doc blob shas named · every reference resolves
· one user story with all three clauses non-blank · every part has at least one Gherkin scenario
with a `@verify=<id>` and a `Verify:` command that routes to an executed proof (issues created
on/after 2026-12-15) · a `produced:`/`live:` scenario names an open `acceptance-blocked-by #N` gate
and a declared `test:web` gate is open (issues created on/after 2026-12-16) · no two scenarios share an `@verify` id · the DoR names the six INVEST criteria with the
unit's own evidence (issues created on/after 2026-11-28) · dependencies complete, typed and cited ·
`Blocker: #N` present iff `status:blocked` · programme fields present and resolvable (issues
created on/after 2026-11-18) · a Programme row carrying a placeholder `—`, annotated or not, is
empty for units created on/after 2026-12-22 — an honest `none (reason)` is a value · one-PR scope,
file-disjoint or sequenced · scope corrections
applied.

**Definition of done** — the merge gate: an acceptance-criteria table with one row per scenario,
keyed by its `@verify` id, each row carrying its evidence and the `Verify:` that passed at the PR
head, and the scenario's tagged test is one this PR adds or changes — an existing test outside the
change is accepted only through a cited successful `Recorded run:` (#2054) · **the evidence is an
executed result, not prose**: `scripts/ci/scenario_attest.py` must attest the id against the head's
test run (JUnit), a declared harness, or a produced `unit-verification/v1` row, and an unfilled,
skipped or absent node refuses the PR with `unit_scenario_unverified` · the unit's own Definition
of Ready is still met at the PR head (`unit_dor_unmet` otherwise) · the repo gate is
green at the exact head · tests added/updated per part,
none skipped · docs updated · migrations/ledger and `--check-lock` handled when touched · a unit
that closes the slice's last open issue updates that slice's `scripts/v2-slice-artefacts.json` row
to the measured shape (tables/actions/modules) and runs
`python3 scripts/build-coverage.py --check` · live verification recorded where deployment is a
prerequisite · every CARRIED-BY-#9 part re-checked on merged main · one PR `Closes #N` MERGED,
issue closed, branch deleted.

**Closure** — the owner ruling of 2026-12-11: a closure review carrying **any** open item is not a
closure. An item deferred to a later tranche, named as a follow-up, or left with an owner is still
open; the project stays open until it is delivered at full scope. Two arms enforce it:
`scripts/ci/tests/closure_reviews.sh` refuses the record (the eleven 2026-12-11 reopen-debt keys are
frozen and may only shrink), and `projects.close_request` / `projects.close` refuse
`409 closure_open_items_present` when the project's published `closure-review` document still records
one. `## Open items` reads as closed only when empty or exactly `none`, `no open items`, or `None.`.

**Closure of a unit and the programme structure (2026-12-22, #3398).** A closed unit is closed on
executed evidence: its `## Definition of done` table carries one row per scenario with a filled
evidence cell (no `to fill`, `—` or blank) and the unit links the PR that closed it. A premature
closure — unfilled or missing DoD evidence, no linked PR, or a closed issue still carrying
`status:claimed` — is reported by `scripts/ci/board.py` (rules G1–G3), and a closed unit that
fails either arm is reopened (to fill the evidence) or the missing delivery evidence is recorded;
it is never left closed on `to fill`. Every open unit also carries its tranche milestone (`T<n>`),
the matching `T<n>` tranche label and exactly one rollup parent (a native sub-issue of a rollup,
never #784 directly); the label/milestone tranche number must agree with the unit's Programme
`Tranche` row, each tranche has a rollup, and a rollup over 90 direct sub-issues is split
(rules G4–G10). A closed tranche that still carries active projects (snapshot reconciliation) and
any reconciliation status-count/total contradiction is reported, never fabricated (rules G11–G12).
An owner governance decision is recorded in a dated decision record
(`docs/plans/programme-governance-decisions-YYYY-MM-DD.md`) naming the owner and the exact
live-app operator act for each decision; the design-pack snapshot is refreshed after recording
(#3350), and the governance harness reports `pending-live` and exits 3 when the snapshot has not
yet observed a decision rather than attesting unobserved live state. `scripts/ci/board_repair.py`
emits the exact dry-run `gh` commands and decisions for these gaps and never applies them. The
governance reports trust the published snapshot's own dated figures (`docs/design/data/msp.json`,
else the tracked `docs/plans/PROGRAMME-PROGRESS.md`) and re-derive nothing live: G11/G12 can only
report what that snapshot records, so a stale snapshot reports stale facts — refresh it after
recording (#3350).

The design-pack core invariants (`bash scripts/ci/design-pack.sh --core`) run the coverage schema
gate (`docs/design/scripts/check-coverage.cjs`, which derives `coverage.json` through
`python3 scripts/build-coverage.py` when the build output is absent), standards generation and
the action registry consistency check. A failure naming `a
non-built project has no open unit` means the slice that just closed still carries a curated row:
update its `scripts/v2-slice-artefacts.json` entry to the measured shape and re-run the check.

A `status:blocked` issue carries a plain line starting `Blocker: #N`; a `Blocker:` mention inside
prose or a checklist is not a blocker line. The number is an issue, never a PR.

## Labels and states

| state | label | meaning |
|---|---|---|
| ready | `status:ready` | open, no `## Claim` block, no live branch for it, no linked PR — safe to claim |
| claimed | `status:claimed` | branch pushed + claim comment; work in progress — with or without an open PR |
| in review | (native) | one non-draft PR open with `Closes #n`; the claim label stays on the issue until it merges |
| blocked | `status:blocked` | body carries a plain `Blocker: #N` line naming an open issue, **and an owned, dated register row (or a coach card) exists**; do not claim |
| needs human | `status:needs-human` | a decision/credential/permission the session cannot supply |
| done | closed | PR merged; `Closes #n` closed it; branch deleted |

Every deliverable also carries `unit` and its slice label (`S02` … `S21`; two labels when it
spans plans).

A unit that delivers a WBS work package also carries **`wp:<node-uuid>`** — the node id from
`docs/design/data/msp.json`; the pack joins the work package to the issue by that label. An issue
with only a project-key label is **Project-level**; an issue with neither is **Programme-level**.
Never invent a node id — the pack's `wpLabelProblems` reports an unknown or malformed one.

⚠️ **Assignment is not available with this repo's GitHub App token** — `gh issue edit
--add-assignee` fails with *"Assigning agents is not supported with GitHub App installation
tokens"*. Do not depend on the assignee field. The claim is: `status:claimed` + the pushed
branch + a claim comment naming the branch and HEAD. The branch is the lock; the label and
comment are the readable signal.

⭐ **The labels are checked, hourly, by `scripts/ci/board.py`** (`.github/workflows/board.yml`).
The label is written by hand after the branch is pushed, so it is the step that gets skipped —
measured 2026-11-15, four issues carried `status:ready` while their work was live (#137/#140, then
#149/#151 created ready and claimed without the label moving), and two stayed `status:blocked` on a
blocker that had closed. `reap-stale-claims.sh` cannot see any of it: a claim is a *remote branch*.

- **Automatic, one direction only.** An issue carrying `status:ready` while a branch `issue/<n>-*`
  or an open PR names it is relabelled `status:claimed`, with one comment naming the evidence. The
  check never moves a **claim** back to `ready`: a check that could return a live claim to the pool
  is worse than the drift it repairs.
- **Automatic, the stale block only.** A `status:blocked` issue whose *every* line-starting
  `Blocker: #N` names a positively **closed** issue is relabelled `status:ready`, with one comment
  naming each closed blocker. The block's own clause is "naming an OPEN issue", so this is the
  mechanical half. It never releases a `status:claimed` issue, and it never acts on a `missing` or
  `unknown` blocker, or a body with no conforming line: a typo or a failed lookup is not evidence of
  closure, so those are reported only.
- **Reported, never applied.** `status:blocked` with no line *starting* `Blocker: #N`, a blocker that
  is missing or could not be looked up, and `status:claimed` with no branch, no PR and no update in
  48 h. Releasing a claim is a human decision — the same reason the reaper defaults to report mode.
- **By hand:** `python3 scripts/ci/board.py --repo <owner/name> --dry-run` (exit 1 when a fix is
  pending); `--dor N` (exit 1 when a `unit` issue created on/after 2026-11-18 has a missing or empty
  `## Programme` field). The fixtures run in the `checks` job; the job summary is the record.

## Closure rule

A `unit` issue's GitHub state is a record the programme reads, so it may not close without
protocol evidence (owner decisions 2026-12-22; forward-only from **2026-12-22**). The gate is
`scripts/ci/issue_integrity.py --issue N --event closed`, run by the session that closes the unit;
it leaves non-`unit` issues (rollups, programme issues) untouched.

- **completed** is valid with a merged closing PR (`Closes`/`Fixes`/`Resolves #N` in a merged PR
  body, a merged `closedByPullRequestsReferences` entry, or a `scripts/proof/adopted.json`
  adoption record) OR a recorded completion class from the delivery-link classifier (`record`,
  `already`, `covered by`, `supersede`, explicit `duplicate`, a recorded `<!-- decision -->` /
  decision line, or an owner-approved `scripts/proof/superseded.json` entry). `unknown` or no
  evidence is premature: the gate reopens the issue and comments the gaps. For a unit created
  on/after the content-contract baseline (**2026-11-28**), the same forward-only date switches
  as `board.readiness_verdict` (`INVEST_SINCE`, `DOD_EVIDENCE_SINCE`, `ROUTE_SINCE`,
  `PRODUCED_GATE_SINCE`, `PROGRAMME_VALUES_SINCE`, `story_required`) are applied with
  `issue_contract.contract_gaps(...)`; remaining DoD/scenario-contract gaps make the closure
  premature. Earlier merged deliveries are exempt.
- **Proven live** (owner decision 2026-12-28; closures from that date, for `unit` issues and
  `work-package` anchors). `Closes #N` closes the issue at the merge, before the deploy, but the work
  is not done until its merge commit is contained in a live version on which the complete live corpus
  passed. Work merged into `project/<KEY>` is judged by the roll-up commit that brought it to `main`
  and is "not on main yet" before that. Evidence other than a closing PR (adoption, `record`,
  `already`, `covered by`, `supersede`) counts only when the PR it names is proven; a `duplicate`,
  a decision and an issue closed as not planned have nothing to prove.
  - `python3 scripts/ci/walk_live.py proof --repo nonagenticai/conveyor --sha <merge>` answers it from
    the record `walk-live.yml` publishes, and asks GitHub whether the run named there is a
    `walk-live.yml` run on `main` whose corpus passed and which published that version, with that
    version's full number of scenarios. Missing, incomplete or unreadable is not proven.
  - `issue_integrity.py --issue N --event closed` prints `NOT DONE` with the reason and exits 1, also
    with `--apply`; the nine-gate evaluator fails G7. Neither reopens or comments.
  - `merge-flow.yml` runs `issue_integrity.py --unproven-closures` every 15 minutes: every issue closed
    for more than 3 hours and not proven live stands in the one tracking issue labelled
    `closed-not-proven-live`. A merge that deploys nothing is proven by the next green live run.
- **NOT_PLANNED** is valid ONLY with an explicit recorded disposition in the title, body or
  comments. The accepted case-insensitive patterns are: `duplicate of #N`, `superseded by #N`,
  `replaced by #N`, `owner decision`, `decision #N`, `not planned because ... #N` (within 240
  characters on one line), or the `<!-- decision -->` marker. The bare state reason is not
  evidence: the gate reopens it as `not_planned_unexplained`.
- Comments are idempotent (`<!-- issue-integrity:closure -->` / `<!-- issue-integrity:hierarchy -->`
  plus a body hash); a repeated run posts no duplicate. Historical premature closures are
  remediated by `python3 scripts/ci/issue_integrity.py --reopen-premature` (dry-run by default;
  `--apply` comments and reopens the premature set; optional `--since-closure ISO`). It skips
  rollups, non-`unit` issues, already-reopen issues and already-marked closures, and by default
  does **not** reopen a `contract_incomplete` closure that already carries delivery evidence
  (merged PR / adoption / recorded class): it reports those under
  `contract_incomplete_not_reopened` instead of re-queueing delivered work for a record-format
  gap; `--include-contract-gaps` opts into reopening them too.

## Hierarchy binding

A new `unit` issue must bind to the programme hierarchy **tranche -> project -> work package**
(owner decisions 2026-12-22; forward-only for issues created on/after **2026-12-22**). Checked
on `opened`/`edited`/`reopened` by the same workflow; the gaps are posted once under
`<!-- issue-integrity:hierarchy -->`. Older issues are informational only and never gated.

- **Project.** Exactly one known project-key label (the project's `key` from the programme
  record; the explicit `project:<key>` form is also accepted). A missing, unknown or multiple
  project key is a gap.
- **Tranche.** The `## Programme` table's `Tranche` value must resolve to a number and equal the
  project's tranche in the record. The milestone must be `T<tranche>` (missing or mismatched is
  a gap).
- **Work package.** Every `wp:<uuid>` label must resolve to a `wbs_node` of kind `work_package`
  belonging to that project (malformed, unknown, foreign or wrong-kind labels are gaps). When
  the project has WBS `work_package` nodes, the issue must carry at least one `wp:<uuid>` label.
- **Reusable.** The record and link convention are generic (`scripts/ci/programme_hierarchy.py`:
  `LinkConfig`, `load_record`, `resolve_issue`; default record `docs/design/data/programme.json`
  + `docs/design/data/msp.json`), so another programme or repository reuses the same convention
  with its own record and prefixes.

## Blockers are owned and aged

A blocker is a register row (`kind='issue'`) with an owner and a `review_at`, or a dated coach
card — never a comment that only records it (#1157). The action refuses an open issue without
either (`issue_incomplete`); `scripts/check-registers.py --check` reports unowned, undated and
overdue rows in every register group, and the `delivery-governance` CI job runs it.

| Class | Record |
|---|---|
| red CI twice | coach card + a register row naming the failing context |
| a dependency on another unit | the dependency row, owned by that unit's role, with `review_at` |
| a decision or credential the session cannot supply | `status:needs-human` + a register row owned by the deciding role |
| an environment/infra wait | a coach card, linked from a register row when it has an owner |

**Enqueue and leave.** One bounded check per blocker — at most 10 min, one `gh pr checks` or one
queue read — then the next unit or the handoff. `gh run watch`, sleep loops and multi-hour polls
are refused: an enqueued PR or a dated blocker needs no supervision. The PMO (`pmo-lead`) owns
the register write; the coach (`kanban-coach`) owns the card; the delivering session names the
blocker in the issue body and the handoff.

## Claim — four checks, then push

From any checkout, before creating a branch:

```bash
gh issue view N --json state,labels,comments,closedByPullRequestsReferences
gh pr list --state all --search "#N"          # any PR that closes it
git ls-remote --heads origin "issue/N-*"      # any live branch for it
git log origin/main --grep "#N" --oneline     # already merged
```

All four must be empty. If any is non-empty the issue is claimed: **join it**, do not create a
parallel branch.

The body's `## Claim` block is the fifth check: a body that names a branch and a HEAD is claimed,
even when the branch list looks empty. Read it before the branch list.

Then check the issue's **Definition of ready** (above). If it fails, do not create a branch: comment
the exact gaps (missing headings, a reference that does not resolve, a part with no `Verify:`
scenario, a `Blocker:` line that disagrees with the label) and stop — or fix the body first if you
are its author. Claiming an unready brief is how a session re-derives the plan inside a branch.

Claiming (unclaimed case):

```bash
git fetch origin
git worktree add -b issue/N-<slug> .worktrees/issue-N origin/main
git commit --allow-empty --signoff -m "claim: conveyor#N <slug> (nonce $(uuidgen))"
git push -u origin issue/N-<slug>
git ls-remote --heads origin refs/heads/issue/N-<slug>   # MUST equal git rev-parse HEAD
gh issue edit N --add-label status:claimed --remove-label status:ready
gh issue comment N --body 'Claimed. Branch `issue/N-<slug>` at `<sha>`.'
```

`--signoff` is required, not stylistic: DCO 1.1 runs as step `id: dco` inside the `policy` job in
`ci-public.yml` over every non-merge commit in the PR; it reaches the required `checks` context
through `policy` (it is not a standalone required context). An unsigned claim marker reds `policy`
and therefore `checks`, failing the whole PR (measured on conveyor#2022).

**Work-package claim (ADR 0043).** The
claim is made on the work-package anchor issue (`work-package` + `wp:<uuid>`): check
`git ls-remote --heads origin "wp/*-<wp8>-*"` and `gh pr list --state all --search "wp:<uuid>"`
as well as the anchor's four checks. A PR that names the full `wp:<uuid>` is the same work package
— resume it. A branch hit is only a candidate, because several work packages may share the `wp8`:
read its claim commit or PR for the full id. Create the
branch `wp/<project-key>-<wp8>-<slug>` from the anchor, run
`python3 scripts/ci/work_package_claim.py --repo nonagenticai/conveyor --ref <branch>` (exit 0
ready; add `--wp <uuid>` when it reports a shared `wp8`), push its claim marker before the work, and record the branch in the anchor's `## Claim`
block. Tasks are commits on that branch or nested `task` issues (native sub-issues); they never
create a branch or PR. A branch push runs no compile CI (`preflight.yml` is manual dispatch only).
The package lands on `project/<KEY>` without a PR of its own. The `issue/N-<slug>` claim above is
for an urgent repair.

Write the `## Claim` block in the same operation — it is the machine-readable half of the claim:

| Field | Value |
|---|---|
| Branch | `issue/N-<slug>` (legacy) or `wp/<project-key>-<wp8>-<slug>` (new work) |
| HEAD | `<sha>` |
| Session | `<host>/<agent> (claim nonce <nonce>)` |
| Updated | `<YYYY-MM-DD>` |
| Adopted-from | `<previous claim>` or — |

Update the HEAD field on **every push**. A session that sees `status:ready` plus a Claim block has
found a claim, not a stale label.

- The marker commit **must carry a unique nonce**. Two sessions' "empty" marker commits can
  otherwise share parent/message/second and therefore the same SHA; the loser's push then
  succeeds as "up to date" and both believe they claimed.
- Verify the remote SHA after pushing. If it is not yours, you lost the race: fetch the branch
  and join; **never force-push**.
- Work only in `.worktrees/issue-<n>`. Never create a branch or commit in the shared root
  checkout — another session's branch is checked out there.
- If an in-flight branch predates its issue (`lane/*`, `slice/*`), record the branch in the
  issue body and adopt it. ⚠️ `block-duplicate-pr.py` refuses a PR from `slice/*`, so at ship
  time land the adopted HEAD on its `project/<KEY>` branch (§ Which branch may target main).
- If a PR already exists without an issue, create the issue for it (the full contract), record the
  branch and PR in the body, comment on the PR with the link, and add `Closes #N` to its body. The
  PR's owner keeps the work; never push to that branch. `conveyor#38` (PR #36) is the worked
  example.

### Fork claim — no write access

A contributor without write access cannot push `issue/N-<slug>` to this repository or apply a
label. The claim is still the same four checks; a maintainer performs the writes:

1. The contributor comments on the unit issue with their plan and states they will take it.
2. A maintainer runs the four checks, applies `status:claimed`, and replies with the claim time and
   the comment link (the claim record is the comment, not a branch in this repository).
3. The contributor creates `fix/<slug>` in their fork and opens a PR from
   `<owner>:fix/<slug>` to `nonagenticai/conveyor:main` with `Closes #N`.
4. Every check is performable from the fork:

```bash
gh issue view N --repo nonagenticai/conveyor --json state,labels,comments,closedByPullRequestsReferences
gh pr list --repo nonagenticai/conveyor --state all --search "#N"
git ls-remote --heads origin "issue/N-*"                         # origin = your fork
git ls-remote --heads https://github.com/nonagenticai/conveyor "issue/N-*"
git log upstream/main --grep "#N" --oneline
```

Never force-push a branch you do not own.

## Abandonment and adoption

A claim is **abandoned** when 48 hours have passed since both the last push to its branch and the
last comment on its issue. A claim that is merely idle is not abandoned — a status comment holds it,
and waiting on CI or on a blocker is normal.

Any session may adopt an abandoned claim after the four checks, without the original session's
permission. Adoption is:

- work on the **same** branch; never create a parallel branch and never force-push;
- post a takeover comment naming the branch and HEAD you found;
- record `Adopted-from` in the `## Claim` block, and update it as you push.

`/issue-sweep` reports an abandoned claim (class `abandoned-claim`) and names the adoption action;
it does not mutate anything. If the original session returns, it joins the branch — the branch's
HEAD is the arbiter and the latest `<!-- handoff -->` comment is the state.

### Supersede — the record for a unit that cannot pass retroactively

Some completed units carry historical facts (two PRs, three or four CI runs) that no later work
can change; a replacement delivery is the only path. `scripts/proof/superseded.json` pairs each
such original with its replacement, a date, a reason and evidence. The collector retires the
original from the certified population only when the replacement is completed, passes the model
and is not itself superseded; a stale entry, an unknown unit, a failing or chained replacement, or
a cycle in the map fails closed. Facts are never rewritten: the original's observed facts and
refusal remain in `units.json` and are printed in the report's supersede table. Each entry is
owner-approved; a session prepares the evidence and never retires a unit on its own.

## The console — a front door, not a second protocol

The operator console at `conveyor.nonagentic.ai/design` runs the programme's day-to-day surfaces
against the tenant's own rows. It is a **front door to the platform**, not a second delivery
protocol:

- **Projects** are live: an operator can create, edit (`projects.update`, If-Match), close and
  execute a project. The plan stays the repository's Markdown document; the project's `meta.plan`
  is a link, never a copy.
- **Outputs** are text rows on the `document` table, attached to a project and optionally a card.
  An output is **private until a person marks it publishable**; the public snapshot carries only
  published, active rows, and the publish path renders each one to static HTML.
- **Feedback** is a `feedback`-labelled GitHub issue. The console can intake it into a project's
  intake lane (`cards.create` carrying `meta.issue`); the issue itself is not modified.
- **Publish** enqueues `publish.design`, which rebuilds the pack and opens a pull request from
  `publish/design-*`. That PR is refused (`publish_branch_retired`): the pack is a build output, and
  `publish-pack.yml` publishes it from `main`. The last such PR is from 2026-11-20. Until the job is
  changed, run `publish-pack.yml` instead of the button.
- the GitHub issue is still the unit and the pushed branch is still the claim; a card created
  from the console carries `meta.issue` and is a view of the unit, never a substitute for it;
- the console cannot open a delivery PR, merge, or edit a label — those stay the protocol above;
- `conveyor admin intake` and the console both call `cards.create`, so the two paths cannot
  produce different rows.

A published output is **not** evidence of delivery: the DoD still requires the unit's acceptance
command and a merged PR. The console records what the programme knows; it does not shorten the
gate.

## Work and gate

- Commit freely on the issue branch (commits are free). Branch pushes run **no** CI: `ci-public.yml`
  triggers only on `pull_request`, `merge_group` and `push: main`, and `preflight.yml` is manual
  `workflow_dispatch` only (owner direction 2027-01-02 — pushes must not burn compile runners).
  Ordinary PRs run the static-only `pr-static.yml`; full compile/lint/tests belong to
  project/tranche integration PRs, `merge_group` and `push: main`. Pushing to "see CI" is banned.
  The compile/lint verdict comes from `gh workflow run preflight.yml --ref <branch>` when a session
  explicitly needs it, or from ci-public at integration; the local `gate-affected.sh` run before
  opening a PR compiles and tests nothing.
- A push carries a **completed** slice whose own check exited 0 at that HEAD; the claim marker is
  the only push before the work. A push is never a checkpoint. A pushed branch you will not resume
  is named, with the next step, in the handoff.
- Install the checked-in git hooks once per clone: `bash scripts/install-hooks.sh` sets
  `core.hooksPath=.githooks` and installs `.githooks/pre-commit` (runs `scripts/ci/early-gate.sh`,
  offline static checks that take several seconds; the wall time varies with machine load —
  shell/Python syntax, actionlint when present, the merge_proven/commit_msg_signoff/board
  fixtures), `.githooks/commit-msg` (Signed-off-by) and `.githooks/pre-push` (chains the shared
  `<git-common-dir>/hooks/pre-push`). Run `bash scripts/ci/push-check.sh` before every delivery
  push; never push unfinished commits.
- Run the diff-scoped pre-PR gate `bash scripts/ci/gate-affected.sh` at the exact head before any
  PR (the landed #1009 shard for the diff). Run the affected nextest/design/walk/ratchet checks
  only when the diff touches their inputs; the full gate (`bash scripts/ci/gate.sh`) runs once at
  the final ready-lane head — the full gate once, not per push. `preflight.yml` is manual
  workflow_dispatch only; `gate-affected.sh` no longer requires a hosted verdict at HEAD — it
  runs the static checks and names the affected packages and lock as not proved locally. The full
  compile/lint/test verdict belongs to ci-public at project/tranche integration, merge_group and
  main; `preflight_verdict.py` remains a standalone helper for an explicitly dispatched run.
  `gate.sh` still compiles locally. Both gates run locally — the local Docker path stays the
  default and its secret scan requires `betterleaks 2.0.3`; the remote gate wrappers were removed
  in conveyor#4369.

- **Gate-affected order and fail-fast (measured 2026-12-20).** `gate-affected.sh` runs its checks
  cheapest-first and **fails fast**: once a check fails, no later check runs (previously a stale
  `served-spec.lock.json` on #3149 failed check 1c after 15235 s because the script recorded
  `failed=1` and still ran check 2b's 3h45m test suite; #3148 passed at 15044 s). Order: 0 tracked
  files equal HEAD (an empty diff passes but gets no stamp; a stamp covers the diff against the
  `BASE` the run was given and does not record it) → 1a base
  is current or its merge with the base tip is clean (`git merge-tree --write-tree`, #3464) →
  3/3b migration collision/edited migration → 1b design-pack core invariants (`design-pack.sh
  --core`: coverage schema, standards generation, action registry consistency — offline, cheap)
  → check 5 statics (fmt, metadata, migration ledger, perf budgets, gate text, skills,
  guard/CI fixtures, signoff, diff check, docs, private refs, evidence ratchet, registry, claims)
  → 1d walk coverage → 1c served-spec lock (named, not proved) → 1 the affected-package closure
  (no hosted preflight verdict required) → 2 tests that still carry a changed constant's old
  value (named, not run) → 2b the affected packages' tests (named, not run). Nothing in it
  compiles Rust. The full ci-public suite (project/tranche integration, merge_group and main)
  decides the lock, the tests and the compile/lint verdict. A docs-only or generated-only diff
  keeps the Rust jobs when it changes a
  file that Rust compiles in (`scripts/ci/rust_inputs.py`, #4588); a file that a test only reads at
  run time is not covered by that rule. A branch behind `origin/main` passes check 1a when its merge
  is clean and is refused only on a real conflict, which names the conflicted paths (#3464). Check 2 ignores a const
  defined inside a test file and an old number that is still present in the new const value
  (e.g. an array literal gaining an element).

| stack | gate |
|---|---|
| Rust | `cargo fmt --all -- --check` and `cargo metadata --locked --format-version 1`; the compile/lint verdict is the repo's GitHub preflight or ci-public at integration (`preflight.yml` is manual dispatch only: `gh workflow run preflight.yml --ref <branch>`) |
| docs/skills only | `git diff --check` + every relative Markdown link resolves |

- Paste the command, result and SHA into the PR body. **No PR until green.**
- A unit that adds or removes an action, **or changes an action's input schema**, also runs and
  names in its acceptance: the `registry` and `parity_http_mcp` suites, `--print-openapi
  --check-lock` (refresh `served-spec.lock.json` when it reports), `python3 scripts/build-coverage.py`
  (refresh `docs/design/data/actions.json`), and the design-pack index when a document is added.
  This is the correction for #744, whose two PR reds were exactly a missing parity sample and a
  stale served-spec lock — both invisible to a gate that ran only the crate's own tests.

## Enforcement

Every gate names its command, its trigger and what it refuses. A gate that cannot fail is not a gate (SPEC §5.4);
a verdict in a comment alone is advice.

| Gate | Runs | Refuses | Exit |
|---|---|---|---|
| `board.py --contract N [--json]` | issue opened/edited; any session | a body missing a contract section, an INVEST row with the template's restatement, or a DoD row with an unfilled evidence cell. `--apply` writes `status:not-ready` and one comment carrying the `unit-contract/v1` verdict | 1 gaps, 2 instrument |
| `board.py --claim-check N` | before the claim | the unit's contract gaps, **before** the WIP cap; then the cap itself | 1 refused |
| `.claude/hooks/block-unready-claim.py` | `git checkout -b` / `switch -c` / `worktree add -b` | `issue/<n>-*` on a `ready:false` unit, naming the gaps and `ready_repair.py`; an audited `DOR_OVERRIDE="reason"` admits it | deny |
| `.claude/hooks/block-unmerged-close.py` | `gh issue close` / `gh issue edit --state closed` (`PreToolUse`) | closing a `unit` issue whose linked closing PRs contain no MERGED PR; an audited `CLOSE_OVERRIDE="reason"` admits it, unreadable input fails open visibly (#3548) | deny |
| `board.py --branch-claim REF` | the `create` event, server-side | writes the gaps comment where the claim is read | 2 instrument only |
| `board.py --governance` / `board.py --snapshot PATH` | `board.yml` and any session (report-only) | reports the G1–G12 programme-structure gaps over all open/closed issues, all PRs and the snapshot: closed-unit DoD evidence (G1), closed stale claims (G2), closed issue without a linked PR (G3), open unit milestone / T-label / open rollup parent (G4–G6), label or milestone contradicting the Programme `Tranche` row (G7), rollup over 90 sub-issues (G8), unit or closed rollup directly under #784 (G9), tranche without a rollup (G10), closed tranche with active projects and reconciliation count contradictions (G11–G12); never fabricates evidence or remaps T18/T20 | 0 report-only (1 when other fixes are pending) |
| `scripts/ci/board_repair.py` | operator/session; read-only | turns the board findings into a dry-run plan: exact `gh` commands for mechanical repairs (stale claim removal, milestone, T-label, rollup parent, label/milestone alignment, #784 hierarchy) and decisions with options for evidence, contradiction and owner acts; never writes to GitHub | 0 clean, 1 repairs/decisions pending, 2 unreadable input |
| `scripts/ci/tests/programme_structure_rules.sh` | `ci-public.yml` (`programme structure rules` step) | the GOVSTRUCT.1–5 fixture matrix over `board.py` and `board_repair.py`: a G-rule that stops reporting, a planner that stops emitting the exact command/decision, or a repaired board that is not clean and idempotent fails | 1 fixture |
| `scripts/ci/tests/programme_governance_decisions.sh` | `ci-public.yml` runs `GOVDEC.1`; `GOVDEC.2` is an on-demand status report | GOVDEC.1: the dated decision record must name #3398, every D1–D5 decision, its owner and the exact live-app operator act (five mutations must fail). GOVDEC.2 reads the current snapshot: exits 3 with `pending-live` naming unobserved decisions, exits 0 only when all five are observed, exits 2 when the snapshot is unreadable; fixture snapshots pin both directions. GOVDEC.2 is not a CI gate while its honest verdict is `pending-live` (exit 3) | 1 GOVDEC.1, 3 pending-live (GOVDEC.2), 2 unreadable |
| `pr_contract.py` | the PR (`pr-contract` job, a need of `checks`) | `unit_dor_unmet` — the linked unit's DoR still has gaps at the PR head; `unit_scenario_rewritten` — the PR's DoD `Verify` is not the command the issue declared (units created on/after 2026-12-15). It judges **every issue the PR closes**: GitHub's own list, the body's keywords and the commit messages'. The output names each refused issue. `closes_other_repository` — an issue it cannot judge; `pr_fact_unreadable` — a read that failed or came back short | 1 gaps, 2 unreadable |
| `pr_route.py` | the PR (`pr-contract` job) and every PR of a merge group (`checks` job) | `tranche_route_only`, `tranche_fork_forbidden`, `fix_branch_reserved`, `automation_head_forbidden`; `pr_fact_unreadable` in the queue (§ Which branch may target main) | 1 refused, 2 unreadable |
| `scenario_attest.py` | the PR (`scenario-attest` job, a need of `checks`) | `unit_scenario_unverified` — a `@verify` id whose proof route produced no passing result at the head: `test:rust`/`test:web` absent, skipped or failed in the JUnit; `harness`/`script` not executed, non-zero or timed out; a `harness` route whose harness is classified `source-seam` or `receipt-read` (`scripts/ci/harness_kinds.py`, overrides in `scripts/ci/harness-kinds.json`) refused for a UI (`test:web`/e2e-tagged) or `live:`/`produced:` scenario unless an executed web JUnit case carrying the tag at the head or an allow-listed produced record at the head attests it (`offline-behavioural` and `executed` harnesses keep proving scenarios); `produced` at another commit, with no allow-listed producer (`scenario-attest`, `lean-model`, `web`, `acceptance`, `release`), with no open `acceptance-blocked-by` gate (a DoR gap on units created on/after 2026-12-16), or missing without one; a `test:web` row with no Playwright JUnit of a `web.yml`, `walk.yml` or `bevy.yml` run dispatched at the same head (`gh workflow run web.yml --ref <branch>`, then rerun the job; no pull request starts those suites, #4848) (then `deferred`, counted, never passed, and allowed only when the issue declares an `acceptance-blocked-by` gate; otherwise `unit_scenario_unverified`); the job uploads its `unit-verification/v1` record named with the head sha, `producer: scenario-attest` | 1 unverified |
| `scripts/ci/check-ignored-tests.py` + `scripts/ci/tests/ignored_tests_honesty.sh` | CI gate and any session | a new `#[ignore]` in a Rust test with no linked issue/unit reference (`#N`, `issue/N`, `unit N`) and no owner/marker declaration in `scripts/ci/ignored-tests.json`; reports all 41 current occurrences in 14 files (32 attributes, 9 doc-comment mentions) with file/owner and makes `proof_bridge_witnesses.rs` (12) and `search_eval.rs` (1) explicit | 1 unreferenced |
| `scripts/ci/tests/web_no_fixture.sh` | every destination-screen check and `scripts/ci/tests/evidence_honesty.sh` | a destination screen rendering a lowercase fixture binding, a static/const dataset, a `data-fixture=` attribute, a fixture include payload, or a row-shaped `json!` literal | 1 fixture |
| `scripts/ci/tests/test_closure_live_receipts.sh` + `scripts/ci/receipt_status.py` | `ci-public.yml` closure live receipts | a receipt line recording GATED/NOT-RUN/UNPROVEN/NEEDS-LIVE as proof of a scenario (a later measured row for the same id supersedes an earlier GATED row; an exercised receipt passes) | 1 GATED/missing; a GATED row passes only when its id is listed in `docs/evidence/gated-receipt-waivers.json` with an issue OPEN in the embedded issue registry of `docs/design/data/programme.json`; closed/unknown/unreadable/unwaived fails closed | 1 GATED/missing |
| `acceptance_producer.py` | the post-merge acceptance job at main's sha, over every unit merged in a bounded lookback window (48 h default, or `--since-sha`/`--since`) | closes every deferred `produced` row and every gated `test:web` row with an `acceptance` producer record at that sha only when its named gate actually ran (closed issue + merged closing PR + recorded successful acceptance result); closure alone keeps the row deferred and names it stale in the machine-readable board report, uploaded artifact and job summary — a deferral is never permanent | 0 (reports stale deferrals) |
| `ready_repair.py --issue N` | when a unit is not ready | nothing — it prints the derived repair and the human items; it never writes to GitHub | 1 gaps |

The two PR-side refusals are forward-only from their recorded dates (`DOR_GATE_SINCE`, and
`DOD_EVIDENCE_SINCE` for the evidence cell), so a lane already in flight when a rule lands is never reddened by it.
The readiness queue leads with the cheapest repair: `board.py --not-ready` orders by gap count, and
`board.py --dor-metrics` reports the gap histogram the DoR is improved against.

Repo-level `PreToolUse` hooks (registered in `.claude/settings.json`; eleven — the original eight
plus `block-pr-flags.py`, `block-unmerged-close.py` and `block-docs-only-pr.py`) and the
checked-in `.githooks` chain enforce the protocol:

- `.claude/hooks/block-shared-root-commit.py` denies `git commit` in the shared root checkout and
  names the exact worktree command. Commits in `.worktrees/issue-<n>` are allowed.
- `.claude/hooks/block-unissued-pr.py` denies `gh pr create` unless the head branch matches
  `issue/<n>-*`, the body carries `Closes #<n>` (or `Fixes`/`Resolves`), and it has the four
  delivery-contract headings `scripts/ci/pr_contract.py` reads.
- `.claude/hooks/block-over-cap-lane.py` denies a new `issue/<n>-*` branch at the WIP cap
  (`scripts/ci/wip.py`, one hundred) unless the command carries `WIP_OVERRIDE="<reason>"` (audited).
- `.claude/hooks/block-unready-claim.py` denies a new `issue/<n>-*` branch on a `ready:false`
  unit (`board.py --contract` gaps), naming `ready_repair.py`; `DOR_OVERRIDE="<reason>"` admits.
- `.claude/hooks/block-unsigned-commit.py` denies `git commit` without a `Signed-off-by:`
  trailer (DCO is step `id: dco` in `policy`, required through `checks`).
- `.claude/hooks/block-unfinished-push.py` denies `git push` carrying a `wip`/`tmp`/`temp`/
  `partial`/`checkpoint`/`fixup!`/`amend!` subject, an unmerged index, or an outgoing range it
  cannot bound (`PUSH_OVERRIDE="<reason>"`). It shares the subject regex and the denial strings
  with `scripts/ci/push-check.sh`, but the resolution is not mirrored: with neither an upstream
  nor `origin/main` to bound the range, `push-check.sh` waves the push through
  (`PUSH OK … (no range resolved)`, exit 0) while this hook refuses it (`no upstream or
  origin/main bounds the push`). `push-check.sh` is wired into no gate — no hook, no
  `early-gate`, no workflow — so this hook is the enforcement.
- `.claude/hooks/block-session-thrash.py` denies shell `gh` poll loops, filler sleeps and the
  eighth identical command (`THRASH_OVERRIDE="<reason>"` audited).
- `.claude/hooks/block-ungated-pr.py` denies `gh pr create` until `gate-affected.sh` passed at
  this HEAD (the `conveyor-gate-ok` stamp), with an audited `GATE_OVERRIDE="<reason>"`.
- `.claude/hooks/block-pr-flags.py` denies `gh pr create --draft` and `gh pr merge --squash` /
  `--delete-branch`; `gh pr merge <n> --auto` is allowed.
- `.claude/hooks/block-unmerged-close.py` denies `gh issue close <n>` and
  `gh issue edit <n> --state closed` for a `unit` issue whose linked closing PRs contain no
  MERGED PR (`CLOSE_OVERRIDE="<reason>"` admits and is logged to `~/.claude/close-overrides.log`;
  a non-unit issue, another repo and unreadable input are allowed). Measured failure it
  prevents: #3458/#3106/#3122 were closed before PR #3542 merged (#3548).
- `.claude/hooks/block-docs-only-pr.py` (owner directive 2026-12-28) denies a docs-only
  `gh pr create` in conveyor: a non-empty branch diff against `origin/main` whose every changed
  path is documentation-only (`docs/**`, `*.md`, `*.txt`, `README`; no code path under
  `crates/`, `apps/`, `scripts/`, `.github/`, `.claude/`, `seed/`, `migrations/`, `Cargo.*`,
  `Dockerfile`). A batch branch (`batch` in the name; CI also wants at least two closed issues), a `project/`/`tranche/` roll-up and a
  diff touching a code path are exempt; unreadable input fails open. The docs fold into the PR
  of the project's code change or an open batch PR; `pr_contract.py` refuses the same shape
  `docs_only_pr` in CI.
- `.githooks/commit-msg`, `.githooks/pre-commit` (runs `scripts/ci/early-gate.sh`, offline static
  gate that takes several seconds; the wall time varies with machine load) and `.githooks/pre-push`
  (chains the shared `<git-common-dir>/hooks/pre-push`) are installed by
  `bash scripts/install-hooks.sh` (`core.hooksPath=.githooks`).

**Work-package PR lineage conflicts (recorded 2026-12-27; owner direction 2026-12-27).** The
hooks, workflow triggers and contracts above still enforce the legacy `issue/<n>-*` head shape:
`block-unissued-pr.py` (`HEAD_RE`), `block-unready-claim.py` (`ISSUE_REF_RE`),
`block-over-cap-lane.py` (`BRANCH_PREFIX`), the `preflight.yml` trigger,
`board.py` (`LANE_REF_RE`), `issue_contract.py`, `pr_contract.py`, `queue_alarm.py`,
`queue_heal.py`, `served-spec-lock.py`, `wip.py` and `control_snapshot.py`.
`scripts/ci/work_package_lineage.py` holds the target rules (`lineage_verdict`, `parse_branch`,
`duplicate_work_package_pr`, `task_pr_forbidden`). The repo hooks, `board.yml` and
`board.py --branch-claim` accept `wp/` branches; a new PR from one is refused
(`scripts/ci/work_package_claim.py`, issue #4166). `preflight.yml` is manual workflow_dispatch only (no branch push trigger). The full conflict report is `docs/evidence/work-package-lineage/2026-12-27-hook-gate-conflicts.md`.

All the hooks **fail open** on an unparseable command: a parse gap must never block every
session. The protocol text is authoritative; the hooks are the seatbelt. Their cases live in
`.claude/hooks/tests/test-guards.py`.

## The PR — exactly one

### One pull request per project

**One PR per project** (ADR 0044), or one per urgent repair. The project's one non-draft PR
`project/<KEY>` → `tranche/<n>-<slug>` carries `Rolls-up: project <KEY>`, `Closes #<anchor>` for each
package, one `Closes #<task>` per task issue, the four delivery artefacts, the evidence and the list of
packages. A second open PR for the same project or the same `wp:<uuid>` (`duplicate_work_package_pr`), a
new PR from a `wp/` branch (`package_pr_retired`) and a PR of a task (`task_pr_forbidden`) are refused.

The list has one entry for each work package in scope, with the full live id and the package's
scenarios. At least one of them must be its own: a scenario that another package lists too only supports:

````markdown
## Parts and acceptance criteria

### `wp:<full uuid>` <title of the package>

```gherkin
@verify=<id>
Scenario: <claim>
  Given …
  When …
  Then …
```

Verify: `<command>`
````

**Before the project PR opens, write the scenarios in the anchor issue of each package.** CI takes them from
there and compares: the list has all of them and no others, with the same steps and the same command.
On 2026-12-30 none of the 383 live packages had a scenario in the record, and 25 had an anchor with their live id.
So for most projects this comes first:

1. Take the package's full id from the programme record (`docs/design/data/msp.json`, or `wbs.list`).
2. Give the package one anchor issue with the labels `work-package`, `<KEY>` and `wp:<full uuid>`. An anchor
   with an older id gets the id of the record; ids are compared in full, never on their first characters.
3. Write the scenarios in the body of the anchor, and copy that part into the project PR. For example:

````markdown
## Parts and acceptance criteria

```gherkin
@verify=LOGIN.1
Scenario: an expired session is sent to the login page
  Given a session that ended an hour ago
  When the person opens the board
  Then the login page opens and the board shows nothing
```

Verify: `cargo test -p conveyor-server --test integration login_session::expired_session_is_sent_to_login`
````

Each command names a test or check that exists in this repository and that the project adds or changes. When
an existing test already proves the scenario, say why in both places, below the `Verify:` line:
`Unchanged-check: LOGIN.1 — <reason of at least one sentence>`. CI shows that reason to the reviewer. CI cannot
tell whether a test proves its scenario, or which package a commit belongs to; the reviewer judges that.

| Refusal | What to do |
|---|---|
| `package_anchor_missing`, `package_anchor_empty`, `package_anchor_ambiguous` | give the package one anchor with its full id, and write the scenarios there |
| `package_scenario_missing`, `package_scenario_unsourced`, `package_scenario_differs` | make the list equal to the anchor |
| `package_check_unnamed`, `package_check_untouched` | name a test that exists; add or change it, or state `Unchanged-check:` |
| `package_scenario_after_merge` | move the `live:` or `produced:` scenario to the acceptance issue of the tranche |
| `attestation_outdated`, `receipt_list_changed` | the list changed after the tests: run the attestation again |

**A scenario that needs the live service cannot be proven here.** The work is live only after its tranche has
merged. So a package has scenarios that a test proves at the head of the PR. The live proof is a scenario of
the tranche's acceptance issue, which the packages name with `acceptance-blocked-by`. After the merge and the
deployment, `release-manager` runs it against the deployed commit and the scheduled acceptance records it. It
is needed to close the tranche, not to merge it, so it blocks no merge.

Every `@verify` id in the body must be in that list, because the engine wants a result for each id it
finds there. A package that was delivered before stays in the list too, with its scenarios.

```bash
# bring a package into the project (repeat for each one). The package first takes in its project:
git fetch origin && git switch wp/<project-key>-<wp8>-<slug> && git merge origin/project/<KEY> && git push
# test that exact commit; when it is green, move the project forward to it (refused if the project moved):
git push origin <tested sha>:project/<KEY>

# the one PR, when every package in scope is on the branch:
gh pr create --base tranche/<n>-<slug> --head project/<KEY> \
  --title "<KEY> <project title>" \
  --body-file -   # Rolls-up: project <KEY>, Closes #<anchor> + Closes #<task>, the artefacts, the list

# after the merge: the evidence for `wbs.update status=accepted`, the same for each package
python3 scripts/ci/rollup_scenarios.py receipt --repo nonagenticai/conveyor --pr <n> --out receipt.json

# an urgent repair, and nothing else (§ Which branch may target main):
gh pr create --base main --head issue/N-<slug> \
  --title "#N <issue title>" \
  --body-file -   # Closes #N, Urgent-fix, Made-by, Urgent-review, ## Undo, the four artefacts
```

- Non-draft, never a second PR for the same issue, never a push "to see CI".
- **A PR that closes several issues carries each one's artefacts in its own part**: a `## #<n>: <title>`
  heading, with `### User story`, `### Acceptance criteria`, `### Definition of ready` and
  `### Definition of done` below it. A row in one issue's part does not count for another. A `task`
  issue closed beside its anchor (same `wp:<uuid>`) owes evidence only for scenarios of its own. A PR
  opened before `EVERY_ISSUE_SINCE` (`scripts/ci/pr_facts.py`) gets a notice, not a refusal, about its second and later issues.
- One CI run should follow. Red → fix locally and push the same branch (one fix run is legitimate;
  the budget is the PR's full run, the fix run and the merge). Red twice → `status:blocked`, an
  owned, dated register row or coach card, + handoff; stop pushing. Manual preflight dispatches
  are the compile loop and are not counted.
- Take in the base only when the PR must be up to date or conflicts, then once: a project takes in its
  tranche, and only the tranche takes in `main`.
- Before blaming the PR, check `main`: if main is red on the same job, this issue is the
  messenger, not the cause. Record it; do not "fix" someone else's red in this PR. If a required context blocks the merge, the fix is in scope and the issue says so.
- **Definition-of-done gate before merge** (above): every scenario in the issue has an evidence row
  at the PR head, the gate passed at that exact sha, the named tests ran, and every CARRIED-BY-#9
  part was re-checked on merged main. A green check is not the DoD.
- **Merge = enqueue, for a PR into `main`.** A project PR is squash-merged into its tranche without a queue.
  main carries a `merge_queue` ruleset, so a green PR merges through the
  queue: `gh pr merge <n> --auto` (no `--squash`, no `--delete-branch`) enqueues it, and the queue
  squashes on the latest base. `--delete-branch` is rejected outright on a queue repo; deleting
  the branch is a separate step after the merge.
- Confirm with state, never with an exit code: `gh pr merge` exits 0 when it merely enqueued.
  Read `state == MERGED` (or GraphQL `pullRequest.isInMergeQueue` while it waits) before you
  report the PR as merged or delete anything.
- Delete the branch after the merge with `git push origin --delete <branch>` (the queue does not
  delete it for you).
- **A review request means a human decision is pending.** Assignee = whoever must act; add a
  reviewer only when a decision is actually pending, and mark the PR `status:needs-human`.
  `delivery.yml` clears every other request on our PRs, so a request without that label is a
  notification nobody is going to act on.
- The issue closes via `Closes #N`. If it did not, close it with the evidence.

## CI budget

- **Tiered CI** (`ci-public.yml` runs on `pull_request`, `merge_group` and `push: main`):
  `classify` (on `ubuntu-latest` for every event, with the pinned toolchain and a visible
  fail-closed fallback) computes the paths; `checks-early` (#2804, U1, the cheap fast-fail gate:
  `cargo fmt` and the six cheap offline shard/gate fixtures (including #2805 U4 affected
  selection), on a hosted runner with the pinned toolchain, on
  the same events as `checks-fast`) runs before the shards, and both `checks-shard` and
  `checks-merge` wait on it; `checks-fast` (the always-on static gate, run on `pull_request` and
  `merge_group`) carries audit, the remaining contract fixtures, `check-skills.py` and
  the guard tests; `checks-lint` (#4584, the same events, in parallel) carries clippy and the
  served-spec lock and is read by `checks`; package-partitioned `checks-shard` legs (`scripts/ci/shard_packages.py`) run
  on `pull_request` and `merge_group` from the fail-closed affected plan (`affected:N` legs or
  `full` four shards), weighted by measured nextest runtime from run 50806429469 (shards
  3237/3237/3294/3236, max/min 1.02; a cheap `shard-plan` marker names the plan); `checks-doc`
  runs workspace doctests in its own job required by `checks-merge` and `checks`; `checks-merge`
  is the `merge_group`-only aggregate over those shards and `checks-doc` and names a failed
  `checks-early` and a bad plan marker; `checks` is the required aggregate naming the verdict on
  `pull_request`, `merge_group` and `push: main`, naming a failed `checks-early` directly.
  On a docs-only `merge_group` entry (classified from the real queued diff, base merge-base to
  `MQ_HEAD`, with `docs/evidence/*` docs-only; unreadable/unowned/CI paths keep the full plan),
  `checks-early`, `checks-fast`, `checks-shard` and `checks-doc` skip and the skipped
  `shard-plan (docs-only)` marker records the waiver; `checks-merge`, `checks`, `verdict.py`
  and `merge_proven.py` accept that skip only with the valid docs-only marker.
  `policy` carries lint, `dco`
  (`id: dco`), evidence-ratchet and delivery-governance; the PR-path design data jobs
  were removed in conveyor#4578 and the core
  invariants run through `scripts/ci/design-pack.sh --core` (the policy job runs it inside
  `ci_theatre_phase3.sh`, and gate-affected check 1b runs it locally). `publish-pack.yml`, a
  main-only non-required workflow, writes the pack ref the production pods sync; the folded
  `web-gate`/`walk-gate` jobs own their classifiers and suites (see the next point); and
  `lean-model` runs on `lean_needed`. `image` and `service-image` skip at job level on `merge_group`
  by design, accepted by the `merge_proven.py` proof since #2844/#2846 (#2844 closed); the #2803
  service-image PR path gate is live (landed, U3). No local Rust compilation: `preflight.yml`
  is manual workflow_dispatch only (no branch push trigger; `gh workflow run preflight.yml
  --ref <branch>`) and is the compile/lint verdict only (fmt + clippy, no test step, no service
  images), writing no required status. `scripts/ci/gate-affected.sh` requires no hosted verdict
  and runs no test; full compile/lint/tests belong to ci-public at project/tranche integration,
  merge_group and main. `scripts/ci/preflight-affected-tests.sh` is a standalone harness neither
  of them invokes.
- **The browser, game, proof and parity suites run on no pull request (owner decision 2027-01-02,
  #4848).** That includes the roll-ups into `tranche/**` and `main`. `web.yml`, `walk.yml`,
  `bevy.yml`, `proof.yml` and `parity.yml` run on a push to `main` and on a dispatch; `web` and `walk`
  also in the merge queue. `web-gate` and `walk-gate` are required contexts, so on a pull request they
  report in seconds and say that the suite was not run.
  - *A suite needs a reason.* `scripts/ci/suite_scope.py` lists the source of each one. Markdown,
    evidence, fixtures and generated files are no reason. `Cargo.lock` is one only when a third-party
    package changed that the crates of the suite are built from.
  - *A push is compared with the last commit of `main` whose run of that workflow was green*, not with
    the push before it, and so is a queue entry. So a change stays in the range while its run was replaced, cancelled or red,
    and the suite runs again until it is green. When the range cannot be read, the suite runs.
  - *Pushes take turns:* one run works, one newer push waits, and no running suite is cancelled.
  - *A red suite makes `main` red* under its own check on that commit. It is found after the merge,
    so the repair is a new pull request.
- **Landed CI units U1–U6 (live):** #2804 U1 `checks-early`; #2844/#2846 U2 designed
  merge-group skip accepted by `merge_proven.py` (#2844 closed); #2803 U3 service-image PR path
  gate; #2805 U4 affected-package shard selection; #2852 U5 web/walk proven-push skip and
  whole-stack web queue classify; #2917 U6 ruleset reconcile. U3–U6 landed via PR #2919
  (`dc12a5d7ec`), U1 and U2 earlier.
- **CI follow-ups (landed, #2964; sweep restored #2917).** #2964 removed the first
  superseded-generation sweep after it cancelled `merge_group` run 49980004085 (PR #2946):
  the required contexts were green yet the run concluded cancelled, so `merge_proven.py`
  rejected it and main paid a full push rerun. #2917 restored the sweep with the same
  fail-closed selection behind a ruleset gate: `queue-alarm.yml`'s `sweep` job (trusted
  `arc-small` default-branch code, job-scoped `actions: write`, `workflow_run` `merge_group`
  events for `ci`/`web`/`walk`, one global `queue-sweep` concurrency group with
  `cancel-in-progress: false`) runs `scripts/ci/queue_sweep.py --apply`. Before selecting or
  cancelling it reads live ruleset 27178695 and refuses unless the ruleset gate proves the #2917
  target tuple `grouping_strategy: HEADGREEN` with `max_entries_to_build: 1`; an unreadable or
  malformed ruleset fails closed (no cancel, exit 2). The live ruleset 27178695 was moved to
  HEADGREEN / `max_entries_to_build: 1` on 2026-12-27 (owner decision ADR-0043-5; before/after
  ruleset JSON and rollback recorded on #2917), so the ruleset gate opens the restored sweep;
  rolling back to ALLGREEN/build 3 (`grouping_strategy: ALLGREEN`, `max_entries_to_build: 3`)
  gates it inert again, so no `merge_group` run can be cancelled under ALLGREEN. The sweep
  cancels an older active
  `merge_group` generation only when GitHub `compare(H_old...H_new)` proves H_old is contained in
  the newest head (`merge_base_commit.sha == H_old` or status `ahead`/`identical`), the newest
  generation's runs are all active or successful (a failed, cancelled or terminal non-success
  newest head blocks superseding), and an already-completed or already-cancelling cancel is
  non-fatal for concurrent sweeps. An unreadable, missing or ambiguous compare fails closed (no
  cancel); it never cancels the newest head, the triggering run id, a terminal run, any
  non-`merge_group` run, or any `push` run.
  `queue-alarm.yml` keeps `pull_request` synchronize and `workflow_dispatch`; `ci-public.yml`
  carries a `merge_group` concurrency guard, `classify` runs on `ubuntu-latest`, and the Dockerfile
  `web` stage compiles third-party Rust dependencies in a cacheable layer before `COPY . .`.
- **1 full pipeline run per project PR and per tranche PR** (legacy: 2 per issue): one `ci-public`
  `pull_request` run, plus one `merge_group` run for a PR into `main`, plus at most one fix run after a
  red. Branch pushes run no compile CI (`preflight.yml` is manual dispatch only); manual
  preflight dispatches are the compile loop and are not counted. Every run is a verdict, never a
  probe.
- **Affected shard plans (#2805) fail closed.** `classify` selects with
  `scripts/ci/affected.py --fail-closed`: an empty or unreadable diff, any global/CI path, any
  unowned path, or a failed workspace read selects every package (`full`, four shards). An owned
  code diff selects the owning packages plus their reverse-dependency closure and
  `shard_packages.py --packages` assigns only that subset to the smallest safe `--of` in 1..4
  (non-empty groups, each selected target once, within the 1.5x weight bound, and no group
  heavier than the full four-shard assignment's heaviest group; otherwise it fails safe to the
  full four-shard plan). The cheap `shard-plan` job records the expected legs as
  `shard-plan (full|affected:N|docs-only)`; `checks-merge`, `checks`, the merge verdict and
  `merge_proven.py` accept only the declared shards and reject a missing, extra, red, partial
  or unknown-marker run. A `docs-only` marker is valid only when classify proves the queued diff
  is docs-only; it then waives the shards and `checks-doc` while the required contexts still
  report. Shard weights use measured nextest runtimes (run 50806429469); the full four-shard
  assignment weights are 3237/3237/3294/3236 (max/min 1.02).
- **Project PR CI budget (ADR 0044): 1 `ci-public` `pull_request` run per PR, plus at most one
  fix run after a red.** Only the tranche→main roll-up also has a `merge_group` validation. Task
  commits are pushed before the project PR opens and run no compile CI (`preflight.yml` is manual
  workflow_dispatch only, never `ci-public` on branch pushes). A newer push to the same PR/
  branch supersedes the in-progress `pull_request` run through the workflow concurrency group
  (per PR ref, `cancel-in-progress: true`); `push` to `main` and `merge_group` runs keep per-run
  groups with `cancel-in-progress: false` and are never cancelled. A `pull_request` `edited`
  body-edit run keeps its own per-run group (never cancels the code suite) and skips its
  `pr-contract` steps when an in-flight non-edited code run for the same PR head has not started
  its `pr-contract` job, because that run reads the live PR body. Preflight dispatches are the
  compile loop and are not counted. Every run is a verdict, never a probe. The merge-queue
  ruleset (live ALLGREEN/build 3; target HEADGREEN/build 1) is unchanged by this budget text.
- **One validation per merged tree (#2684).** On a push to `main`, `classify` runs
  `scripts/ci/merge_proven.py` for that exact SHA (fail-closed: only a successful `merge_group`
  `ci` run at the SHA with `checks`/`checks-merge`/shards, `policy`, `secret-scan`,
  `no-private-refs`, `checks-fast` and `checks-lint` green (skipped only on the generated-only
  queue path where the jobs are path-skipped), `image` and `service-image` green or skipped (the queue skips both at job
  level by design, #2674/#2844 closed; a red, cancelled or missing job is not proven),
  plus the same-SHA `merge_group` `web` and `walk` runs with their `web-gate`
  and `walk-gate` jobs green — all eight classic required contexts). `merge_proven=true` skips
  `checks-fast`, `checks-lint`, `policy`, `secret-scan` and `no-private-refs`
  on that push, and skips the heavy `web` and `walk` suites too (their `web-gate` and
  `walk-gate` gates pass on the same-SHA merge-group proof); `merge-verdict` remains the
  independent second opinion and `checks` names it. An unproven or direct push runs every gate and
  the whole suite: the shard plan, `checks-build`, the eight shards and `checks-doc`, also for
  generated-only data (#4845). `checks` and `merge-verdict` then judge those results, because
  ordinary pull requests are static-only and nothing else tested the commit. Pushes to `main` take
  turns: a newer push replaces one whose tests still wait, a running job is never cancelled, and
  the replaced commit stays red because it was not tested;
  `lean-model` is never skipped by `merge_proven`. `checks-fast` also runs on `merge_group`, so
  the queue proves the static gate once.
- **The live required set is eight contexts.** Classic branch protection on `main` requires
  checks, checks-fast, no-private-refs, secret-scan, image, service-image, web-gate and walk-gate
  (the kept eight: conveyor#4578 drops design-pack, and protection and rulesets 30623339/30623341 change with that merge; ruleset 27178695 contributes only the merge queue). The workflow comment, this list and
  `scripts/ci/tests/ci_wiring.sh` name the same set; `pr_state.py` reads classic protection and
  the ruleset together. `checks-early` (#2804) and `checks-doc` are internal: they gate the
  shards/aggregate and are named through `checks`, and the live required set stays eight.
  Non-required workflows (`board.yml`, `delivery.yml`, `queue-alarm.yml`) may path-filter their
  `pull_request` trigger; no workflow owning a required context carries a `paths:` filter so a
  required job always reports. Same-repo PRs save rust-cache under the PR-scoped
  `checks-pr-<n>` key; forks never save and the main/merge-group `checks` key is never written
  by a PR.
- **The merge queue validates one group head.** Ruleset 27178695 (`main`, live-verified
  2026-12-30) carries only the `merge_queue` rule: merge method `SQUASH`, grouping strategy
  **HEADGREEN**, `max_entries_to_build: 1`, `min_entries_to_merge: 3`,
  `min_entries_to_merge_wait_minutes: 10`, `max_entries_to_merge: 1`,
  `check_response_timeout_minutes: 300`; the live required contexts come from classic branch
  protection. The ruleset was moved from ALLGREEN / `max_entries_to_build: 3` to HEADGREEN /
  `max_entries_to_build: 1` on 2026-12-27 (owner decision ADR-0043-5). The queue puts one
  PR on `main` per push, and each PR gets **one validation** there. ALLGREEN
  with `max_entries_to_build: 3` is the recorded rollback (the value #2964 reverted the ruleset
  to on 2026-12-16). Under ALLGREEN/build 3 GitHub dispatches one
  `merge_group` build per queued entry and chains each entry's synthetic commit on the previous
  entry's (measured 2026-12-15: a 5-entry queue produced four cumulative builds); the merge
  limits batch the landings, not the builds. Each cumulative generation validates the whole
  group; `merge_proven.py` remains strict, accepting only a successful `merge_group` run at the
  exact SHA. The queue ref `gh-readonly-queue/<base>/pr-<n>-<sha>` names only the
  LAST entry and `sha` is the PREVIOUS entry's commit, so the whole group is
  `compare(<base branch>...head)` and the `ci` and `walk` classifiers diff from the base
  branch merge-base — never `base_sha..head`, which sees only the last entry. The `web`
  and `walk` classifiers judge a queue entry from the last green push run of `main` (#4848), so neither
  an earlier entry's change nor a red or replaced push below it can be missed. `queue_alarm.py` resolves every entry from
  that chain (subjects `(#<pr>)`) and labels `queue-red` only on the single implicated PR whose
  current head matches the queued content; ambiguous or unreadable groups comment without a
  label, and `queue_heal.py` refuses to push unless exactly one entry is implicated and verified.
  `image` and `service-image` skip at job level on `merge_group` (their required contexts report
  skipped).
- **A docs-only PR or merge-queue entry skips the code checks and the build.** When every changed
  path is documentation (`docs/**` including `docs/evidence/*`, any `*.md`, `.claude/**`), the
  public CI's `classify` job sets `docs_only=true` and the code jobs (`checks-early`,
  `checks-fast`, `checks-build`, `checks-shard`, `checks-doc`) plus `image` and `service-image`
  are **created and skipped** — a job-level `if`, never `paths-ignore`, which would leave the
  required contexts missing. `checks` is not skipped: it runs as the required aggregate and
  short-circuits to success on its docs-only branch (`docs-only PR: the code gates were skipped
  by classify`), while `policy` still runs on every non-private event (lint, DCO, evidence
  ratchet, data architecture). On `merge_group` the same docs predicate runs on the real queued
  diff (base-branch merge-base..`MQ_HEAD`); a docs-only queue entry skips `checks-early`,
  `checks-fast`, `checks-shard` and `checks-doc` with the explicit `shard-plan (docs-only)`
  marker, while `checks-merge` and `checks` report success only when that marker is valid. (The
  private archetype has its own classifier, gitops-production#5166.) Budget such an issue as one
  short run, not a full suite. One code path — a `Cargo.toml`, a migration, `.gitignore`, a
  workflow file — or an unreadable/unowned diff puts the whole suite back.
- **The service-image PR path gate (#2803, U3, live).** On a `pull_request`, `classify` computes
  `service_image_needed` with the fail-closed `scripts/ci/classify_paths.py service-image`
  predicate over the `docker/Dockerfile.service` inputs (`docker/Dockerfile.service`,
  `.dockerignore`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/**`,
  `crates/platform/**`) and the gate's own definition (`.github/workflows/ci-public.yml`,
  `scripts/ci/classify_paths.py`). The required `service-image` job runs on a PR only when the
  predicate is `true` and is **created and skipped** otherwise; a push to `main` skips it when
  `publish-service-images` already selects rows to build the same template (mirroring that job's
  guard: `generated_only != 'true'` and a `service_matrix` that is neither `{"include":[]}` nor
  empty) and keeps it when the publish matrix is empty or generated-only (#2938); `merge_group`
  stays job-skipped.
- **One issue is one branch and exactly one PR.** A live `issue/<n>-*` branch or an open PR from
  one is the work in flight; a claimed issue with neither is a reservation.
  **At most one hundred active lanes at claim time (owner decision 2026-12-30; fifty on 2026-12-15; thirty on 2026-12-13; twenty-four on 2026-12-10; eight on 2026-12-08).**
  The owner withdrew the four-lane limit on 2026-11-29 because he had not asked for it; on
  2026-12-07 he asked for a WIP cap, on 2026-12-08 he set it at eight, on 2026-12-10 he raised it
  to twenty-four, on 2026-12-13 he raised it to thirty (the measured live queue plus headroom),
  on 2026-12-15 he raised it to fifty (the measured live queue of 34 active lanes at cap
  thirty plus 14 ready units and headroom), and on 2026-12-30 he raised it to one hundred (the
  measured live queue of 74 active lanes at cap fifty; a permanent change for all sessions, made
  knowing the Mac and CI are already overloaded),
  so it returns deliberately and is checked by an instrument, not by prose. Before a claim,
  run `python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check <n>`: exit 0 admits
  the claim, exit 1 refuses it while one hundred or more lanes are active. Existing claims are honoured —
  the cap closes nothing — and a new claim waits until the count is below one hundred. An over-cap claim
  proceeds only with an audited reason, `--override-reason "<why this lane is admitted>"`, which
  the claim comment records verbatim.
  **Idle ladder, as a report:** a lane with no push and no comment for 12 h is named by the board
  for `status:blocked` + a handoff, at 24 h it is a reaper candidate, and at 48 h it is adoptable
  by the next session (`issue-pickup`). The console's queue page shows every open PR, its blocker
  and its age; pressure is made visible, and the claim gate now bounds it.

## Handoff — mandatory when stopping before merge

Post as a comment on the issue. The next session reads the latest one first.

```markdown
<!-- handoff -->
**State:** HEAD <sha> · PR #<n|none> · CI <conclusion|not-run>
**Done:** <what is on the branch, with evidence>
**Next:** <exactly one step>
**Blocked:** <none | issue # / decision / credential> · register <row id> owner <owner> review <review_at> | coach card <id>
**Gate:** `<exact command>` → <exit/result at this sha>
```

Never end on a verbal status. A session that dies without a handoff forces the next one to
re-derive everything.

## Resume — a previous session's PR

1. Read the issue body, then the latest `<!-- handoff -->` comment.
2. `gh issue view N --json closedByPullRequestsReferences` → the PR; read its body and
   `gh pr checks`.
3. `git fetch origin && git log --oneline origin/issue/N-* ^origin/main`; work in a worktree.
4. Push to the **same** branch. Never create a second branch or PR for the same issue.

## Finding work

```bash
# ready queue
gh issue list --state open --label status:ready --json number,title,labels

# everything by slice
gh issue list --state open --label unit --json number,title,labels \
  --jq '.[] | "\(.number)\t\(.labels|map(.name)|join(","))\t\(.title)"'

# claimed (label, because the App token cannot assign)
gh issue list --state open --label status:claimed

# open unit PRs and the active-lane count against the cap of one hundred
gh pr list --state open --json number,headRefName,title

# the WIP gate: one hundred active lanes at claim time, audited override
python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check <n>
```

Default priority is issue-number order; a dependency blocker always overrides it. Do not claim a
`status:blocked` issue. Blockers are named in the body **and in the register** (an owned, dated
row); when the blocker lands, the owner of that issue flips it to `status:ready`.

⭐ **The programme's live delivery record is #435** (label `programme`): one generated table of
every project — status, tranche, what blocks it, its units — served by the live read model within
30 s (the old bot workflow was retired in #1082/#1083; a scheduled refresh of the build-time
fallback was restored by #3041 and lands through one auto-merged pull request). The retired build-time registry
(`docs/design/data/issues.json`, generated by `scripts/fetch-issues.sh`) was archived in
conveyor#4369; the snapshot carries its embedded issue registry. The same rows download as `https://conveyor.nonagentic.ai/design/data/programme.json`
and `…/programme.csv`. Status there is the delivery unit rows (`development_project`), so a row
that disagrees with the labels is a recorded fact to reconcile from GitHub, never a second truth
to maintain by hand.

For the whole-queue truth report — ready-with-branch, claimed-without-branch, abandoned-claim,
PR-without-`Closes`, open-issue-with-merged-PR, and the branch-to-issue map — run the
`/issue-sweep` skill. It reports and never edits; the owning session (or an adopter, after the 48 h
silence) flips its own labels.

## Issue creation

Use the `/issue-create` skill. It reads the slice plan + its `00-INDEX.md` row + the relevant
`W`/`V` section of `docs/evidence/2026-11-10-plan-audit.md`, dedupes against issues, PRs,
branches and merged commits, **verifies every reference at the baseline**, then writes **one issue
per unfinished slice plan** from `.github/ISSUE_TEMPLATE/unit.md` — the full contract above, not a
summary. It self-checks before `gh issue create`: required headings, every path resolves, every part
has a `Verify:` scenario, and the chosen label matches the Dependencies table. A split is the
documented exception (max 5).

**Issue hygiene is part of the contract.** No issue body or comment may carry a
`scripts/ci/no-private-refs.sh` HARD pattern, a private repository slug, an internal hostname or an
address. Name a private service by its public role (“the licensing service”), never by its
repository path. `issue-create` checks the body before creating it; `/issue-sweep` reports a
leaking body or comment as drift.

⚠️ **Historical:** while the integration train (#9) was open, every code issue was `status:blocked`
with `Blocker: #26`. #9 merged on 2026-11-11 and its files (`control/approvals.rs`,
`eval/signoffs.rs`, `workflow/agent.rs`, `workflow/node.rs`, `migrate.rs`, `served-spec.lock.json`
and migrations `0037`/`0038`) are on main. There is no blanket blocker now: a `status:blocked`
issue names its own open `Blocker: #N`, and an issue whose only wait is the live proof is
`status:ready` with `acceptance-blocked-by: #18`.

## Retired terms

`lane` and `slice` remain as vocabulary for branches and for repos that do not use an issue
queue. From 2026-12-27 (owner direction 2026-12-27, ADR 0043) the unit of delivery is the work
package — one PR, anchor issue `work-package` + `wp:<uuid>`, branch
`wp/<project-key>-<wp8>-<slug>`, tasks as commits or nested issues; the legacy unit issue
remains the anchor for in-flight pre-2026-12-27 lanes. A "train" is an owner-declared exception,
never the default, and needs its own issue and acceptance.
