# 0044 — Hierarchical branch/merge CI: a tranche is a long-living branch, a project is a long-living branch with one PR

**Status:** Accepted · Date: 2026-12-27 · Issue: #4184 · Adoption: 2026-12-29 (owner direction)
Supersedes: ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` where they conflict: a work package has no PR of its own.
- **Amended:** 2026-12-31 by owner decision (#4626). A project has one PR, `project/<KEY>` → `tranche/<n>-<slug>`. It lists every work package by its full id, and each package is accepted on the merge commit of that PR. This replaced the model of 2026-12-30, in which each package had a PR into the project branch (§ Amendment).
- **Adoption:** accepted 2026-12-29 by owner direction, which adopted the "project = one PR" model of 2026-12-28 and settled the four previously open owner decisions (§ Adoption record (2026-12-29)).
- **Scope:** the delivery branch/merge model in `docs/plans/hierarchical-branch-merge-ci.md`, the
  pure resolver `scripts/ci/branch_model.py` and its offline harness
  `scripts/ci/tests/branch_model.sh`.
- **Builds on:** ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` (work-package lineage,
  task = issue or commit, per-scenario receipts); its rule of a PR for each package
  is replaced.

## Context (measured 2026-12-26..27)

- **ADR 0043 measured the cost of the one-PR-to-main model it introduced:** in the window
  2026-12-22..26, `ci-public` ran 1,138 times for 35,557 run-minutes; `preflight` 1,051 runs /
  14,079 minutes; total 62,073 workflow-minutes for 182 merged PRs (≈ 341 per merge). 288
  `merge_group` runs validated 182 merges under ALLGREEN/build-3. PR created → merged median
  **3.0 h**, p90 **12.2 h**, max 52.1 h; only 28 of 182 merged within one hour.
- **Every work-package PR targets `main`.** It waits in the single main merge queue behind every
  other project's PRs, and each merge triggers main validation (and image builds). With ADR 0043's
  one PR per work package (replaced below) this is still one queue entry per WP: the queue serialises projects that
  have no dependency on each other.
- **Owner direction 2026-12-27 (verbatim intent):** "a tranche is a long-living branch to which
  projects within the tranche merge, projects are long-living branches to which work-packages
  merge, and a work-package is a single PR to which tasks commit/push. This should reduce waiting
  time for work to get merged on a branch a lot and allow a higher percentage of time spent on
  actual work rather than waiting on CI runs. The order of execution within each tranche and
  project needs to be properly designed and maintained. This will delay the final feedback of
  merges on main but that is okay. It is extremely important that any work executed actually
  completes units of work that roll up to bigger units of actually completed work, and to NOT use
  PRs as commits."
- **Owner decision 2026-12-31 (verbatim):** "ci takes forever! so one PR per project makes more sense to me,
  and that PR should merge with the tranch, and the tranch close should merge with main."
- **The order is derivable from the record.** `docs/plans/architecture/a3-remediation-plan.json`
  carries 14 tranches (0–13), 80 projects, 294 work packages, 3,155 typed `needs` edges between
  work packages and 203 project dependency edges (`dependencies.edges`), plus each tranche's
  `depends_on_tranches`. The existing pure rules in `scripts/ci/work_package_lineage.py` and
  `scripts/ci/sequencing.py` already enforce the unique active tranche, the accepted scope
  baseline and WP `needs`.
- **What existed at proposal time:** `scripts/ci/work_package_lineage.py:parse_branch`
  recognised only `wp/<project-key>-<wp8>-<slug>` and legacy `issue/<n>-<slug>`;
  `docs/plans/03-DELIVERY.md` still said "`main` is the single integration branch" and
  "long-lived tranche or project branches are not the default"; no roll-up rule, no
  tranche/project branch shape, no per-level CI plan.

## Decision

Adopt a three-level branch hierarchy under `main` with one roll-up ladder and a per-level CI plan,
with one PR per project:

```
main                              ← receives completed tranches only (merge queue, HEADGREEN/build-1)
└── tranche/<n>-<slug>            ← long-living; one per authorised tranche; base of its projects
    └── project/<KEY>             ← long-living; one per project; its one PR targets its tranche
        └── wp/<project-key>-<wp8>-<slug>   ← optional; merged into project/<KEY> without a PR
            └── task commits      ← commits or nested task issues, never a branch or PR
```

1. **Branch topology and PR target.**
   - `tranche/<n>-<slug>` (e.g. `tranche/2-tranche-2`) is cut from `main` when the tranche is the
     unique authorised active tranche (or when a closed tranche is being assembled for its single
     final merge). Its roll-up PR targets `main`. The name is the tranche's name in the record, so
     there is one branch per tranche (`tranche_name_wrong`). The PR brings nothing but merged project
     PRs of this tranche and merged syncs; any other commit is refused by name
     (`tranche_stray_commit`, `scripts/ci/tranche_commits.py`).
   - `project/<KEY>` (e.g. `project/T1`, the project key from the programme record) is cut from the
     tranche branch of the project's tranche. Work packages land on it as commits, or from a
     `wp/<project-key>-<wp8>-<slug>` branch that needs no PR: it takes in the project, that exact
     commit is tested, and the project moves forward to it. The free compile loop runs on
     `wp/**` and not on `project/**`, so Rust work starts on a `wp/` branch.
   - **A project has one PR**, `project/<KEY>` → `tranche/<n>-<slug>`, with `Rolls-up: project <KEY>`
     (`project_tranche_mismatch`, `rollup_marker_missing` otherwise), squash-merged. A second open PR
     is refused `duplicate_work_package_pr`, and a new PR from a `wp/` branch `package_pr_retired`.
   - **That PR lists every work package in scope** under `## Parts and acceptance criteria`, one
     ``### `wp:<full uuid>` <title>`` each, with the package's `@verify` scenarios (§ Amendment).
   - **Main reaches a tranche through `sync/<n>-main` → `tranche/<n>-<slug>`**, the one PR that is merged
     with a merge commit. A squash would give the tranche the text of main without its commits, so the
     next sync and the way back to `main` would meet them again. It closes no issue and lists no package.
     `sync_main.py` proves that it carries nothing of its own (§ Amendment).
   - **The full live id identifies a package.** The first 8 characters are a timestamp that packages
     created together share: 335 of the 352 open packages share them with another. So `wp8` in a branch
     name is the last 8 characters, which no two open packages share, and it is still only a hint: a
     decision reads the full id. An older branch with the first 8 works through the full id in its record. A branch may carry the full id: `wp/<KEY>-<uuid>-<slug>`.
   - **Scope and acceptance come from the newest published record**, not from the snapshot a branch
     pins. `scripts/ci/live_record.py` reads that record and refuses one that `publish-pack.yml` did not
     publish from `main`.
   - A `task/...` branch is refused (`task_branch_forbidden`); a task is a commit on the work-package
     branch or a nested `task` issue closed by the project PR (`task_pr_forbidden`), never a
     branch or PR of its own.
   - Legacy `issue/<n>-<slug>` lanes (in flight before 2026-12-27) keep targeting `main`.
2. **Roll-up ladder and acceptance.** A task is done when its commit is on the work-package
   branch and its local check passed. A **project PR may merge** when it lists every work
   package in the project's scope (the accepted scope baseline when present, else all its WBS work
   packages) and every listed scenario ran and passed at the PR head. A **work package is accepted**
   after that merge, on that one merge commit, with a receipt per scenario (ADR 0043
   `work_package_acceptance/v1`: PR number, merge SHA, scenarios). A **project is complete** when every
   package in its scope is `accepted`. A **tranche is complete** when every project in it is complete
   and every `depends_on_tranches` prerequisite is complete; its branch then
   merges into `main` with a roll-up PR carrying `Rolls-up: tranche <n>`. `main` only receives
   completed tranches; that single final feedback is the deliberate delay the owner direction
   accepts.
3. **Order of execution.** The A3 `needs` edges fix the order: a work package is ready only when
   every `needs` prerequisite is accepted; a project is admitted only when it is in the unique
   active tranche (when one is in force) and its project-level `needs` prerequisites are complete;
   a tranche's `depends_on_tranches` prerequisites must be complete. The order is derived
   deterministically (topological sort, tie-break position then id), never hand-maintained; a
   change is a record write (A3 re-baseline / change control), not a branch edit.
4. **CI per level.** Task commits push to `wp/**` and run only the free `preflight.yml` compile
   loop. A project PR runs one
   `ci-public` `pull_request` suite against its tranche branch, has **no merge queue**, must be up to
   date and merges by squash. `scenario-attest` proves every scenario of every listed package
   (`scripts/ci/rollup_scenarios.py`). A tranche→main PR runs one
   `pull_request` suite plus the `branch-model` check and the existing main merge queue
   (HEADGREEN/build-1 target) and one push-to-main validation. `project/**` and `tranche/**` get
   no push CI. The CI budget maps per level: work package = no
   PR run, project = 1 PR run (+1 fix), tranche = 1 PR run + 1 `merge_group` (+1 fix) + 1 push-main. Per-PR concurrency
   supersession is unchanged.
5. **No PR-as-commit.** A task never opens its own branch or PR (`task_branch_forbidden`,
   `task_pr_forbidden`). A second open PR for the same project, or a PR for a `wp:<uuid>` whose work has
   been delivered, is refused `duplicate_work_package_pr`. A defect found before the merge is
   another commit on the same branch.
   Session guidance (skills and `03-DELIVERY.md`) states that a PR is a unit of delivery, never a
   commit.
6. **Interaction with existing rules.** ADR 0043's work-package identity (anchor issue
   `work-package` + `wp:<uuid>`, `wp/<project-key>-<wp8>-<slug>` branch name, task = issue or
   commit, BDD artefacts, `work_package_acceptance/v1` receipts) is retained;
   the PR that carries a package is the one of its project. The main ruleset (nine contexts + merge queue) is
   retained and applies to tranche→main PRs. New rulesets for `project/**` and `tranche/**`
   carry the same contexts, strict up-to-date, no merge queue; squash for every PR, and a merge commit for a
   sync into `tranche/**`. `checks` refuses a project or tranche PR on which `branch-model` did not run and pass, so
   that job needs no required context of its own. The rulesets are created by an ops step at the A4 boundary (settled 2026-12-29). The hooks,
   `scripts/ci/branch_model.py` and `scripts/ci/pr_contract.py` enforce these targets.

## Alternatives considered

1. **Keep every work-package PR targeting `main` (ADR 0043 as written).** Rejected by the owner
   direction: the main queue serialises unrelated projects; measured median 3.0 h / p90 12.2 h
   waiting and 288 merge_group runs for 182 merges.
2. **One long-living branch per tranche, no project branches.** Rejected: projects in the same
   tranche would race on one branch and the project boundary (scope baseline, project-level
   `needs`) would gate nothing; the roll-up would jump from WP straight to tranche.
3. **A merge queue on every branch.** Rejected: a `merge_group` validation per work package
   doubles the full runs the model exists to remove. With strict up-to-date and squash merge, the
   PR's `pull_request` run (on the PR merge ref) is exactly the merged tree, so no second run is
   needed. The queue stays where entries race and deploy happens: `main`.
4. **Merge commits for the roll-ups.** Rejected: squash gives one commit per project on the tranche
   branch and one per tranche on `main`. Only a sync of `main` into a tranche uses a merge commit.
5. **A PR per task.** Rejected: that is the PR-as-commit anti-pattern the owner direction forbids.
6. **One PR for each work package into the project branch (the model of 2026-12-30).** Replaced on
   2026-12-31: each package paid a full CI run and waited for the one before it.

## Consequences

- `main` receives at most one merge per completed tranche (14 in the A3 plan) instead of one per
  work package (294); the main queue and main push validation drop accordingly.
- Each project pays one `pull_request` suite, whatever its number of packages, and no
  `merge_group` run; the main validation is paid once per tranche.
- Final feedback of integration on `main` is delayed until the tranche completes — accepted by
  the owner direction.
- The pure resolver `scripts/ci/branch_model.py` implements the topology, target, roll-up, order
  and CI-plan rules offline; `scripts/ci/tests/branch_model.sh` (BM.1–BM.8) proves them.
- Workflow, hook and ruleset changes are listed with the exact change each needs in the design
  doc §7 and deferred to the next unit so they do not collide with the in-flight CI-budget
  (#3832) and hooks (#4166) lanes.
- In-flight legacy lanes keep the current protocol (forward-only).

## Gap list (summary; full table in the design doc §7)

| # | Area | Change | Status in this unit |
|---|---|---|---|
| G1 | Branch shapes | `tranche/<n>-<slug>`, `project/<KEY>`, `wp/...`, `main`, legacy `issue/...`; `task/...` refused | **Implemented** in `scripts/ci/branch_model.py` |
| G2 | PR target | `project/<KEY>` → its tranche with `Rolls-up: project <KEY>`; `tranche/<n>-<slug>` → `main`; no new PR from `wp/...` (`wrong_base`, `project_tranche_mismatch`, `package_pr_retired`) | **Implemented** |
| G3 | Roll-up ladder | project PR lists and proves every package → tranche; tranche complete → main; `Rolls-up:` marker | **Implemented** (pure) |
| G4 | Order | WP `needs`, project `needs`, tranche `depends_on_tranches`, active tranche, ready list | **Implemented** (pure) |
| G5 | CI plan | per-level plan, no merge queue below `main` | **Implemented** (pure); workflow edits deferred |
| G6 | Workflows | `ci-public.yml`, `preflight.yml`, `merge-flow.yml`/`merge_flow.py` | Deferred (next unit; #3832 in flight) |
| G7 | Hooks | `block-unissued-pr.py`, `block-pr-flags.py`, claim/cap hooks, `pr_contract.py` | **Implemented**; a new PR from `wp/...` is refused |
| G8 | Rulesets | `project/**` and `tranche/**` rulesets | Ops step at the A4 boundary (settled 2026-12-29) |
| G9 | Docs | `03-DELIVERY.md` § integration branch policy, `conveyor-ci-flow` skill | Updated (skills 2026-12-28; ADR/plans 2026-12-29) |

## Adoption record (2026-12-29)

The owner direction of 2026-12-29 adopted ADR 0044, with the "project = one PR" model, and
settled the four previously open owner decisions:

1. **Branch names — as proposed:** `tranche/<n>-<slug>`, `project/<KEY>` and
   `wp/<project-key>-<wp8>-<slug>`. The tranche number and the project key are load-bearing; the
   slug is illustrative.
2. **No merge queue below `main`:** strict up-to-date + squash merge below `main` (a merge commit for a
   sync); the main merge queue (HEADGREEN/build-1 target) applies only to tranche→main PRs.
3. **Rulesets:** the `project/**` and `tranche/**` rulesets are created by an ops step at the A4
   boundary, not by automation in a PR.
4. **Adoption signer:** the programme owner signs the ADR adoption (owner direction,
   2026-12-29).

## Amendment (2026-12-31, #4626)

The owner decided on 2026-12-31: "ci takes forever! so one PR per project makes more sense to me, and
that PR should merge with the tranch, and the tranch close should merge with main." A project has one
PR. This replaces the decision of 2026-12-30.

**The deadlock, and what removed it.** The engine accepts a work package only on a *merged* PR that
names it, with a receipt per scenario at that merge commit. The project PR could merge only when every
package was already accepted. With one PR per project, each waited for the other. The project PR is now
judged on its evidence, and acceptance follows the merge.

**The way of a project to `main`:**

1. Its packages land on `project/<KEY>`, as commits or from `wp/...` branches merged without a PR. A
   package that is there already without a PR needs nothing more: the project PR is its evidence.
2. `project/<KEY>` → `tranche/<n>-<slug>`: one PR with `Rolls-up: project <KEY>`, `Closes #<anchor>` for
   each package, and the list of packages with their scenarios.
3. The record must be newer than the last push to the project branch, by GitHub's push log, and than the
   newest package anchor of the project. The PR may be younger than the record. One refresh serves every
   project that does not change after it. A later push, also one that only brings the tranche in, needs a
   newer record. A change of the scope in the database without an anchor is not seen here: publish after
   it. Then the checks run again. Squash-merge when green.
4. `python3 scripts/ci/rollup_scenarios.py receipt --repo nonagenticai/conveyor --pr <n> --out receipt.json`
   writes the evidence for the merge commit.
5. Each package is accepted in the programme record with that evidence: same PR number, same merge
   commit. The record is published again.
6. `tranche/<n>-<slug>` → `main` with `Rolls-up: tranche <n>`, when every package of every project is
   accepted. This check did not change.

**What the project PR is refused for.** This replaces "every package is accepted" at this one point:

| Refusal | When |
|---|---|
| `package_list_empty`, `package_missing`, `package_unknown` | the list is absent, leaves out a package in scope, or names one outside it |
| `package_id_replaced` | the id is from the A3 plan. The live packages got new ids, and the engine accepts only those. The message gives the live id when exactly one live package of the project has the same title |
| `package_id_not_full`, `package_listed_twice` | an entry has no full id, or a package has two entries |
| `package_without_scenario`, `package_scenario_incomplete`, `package_scenario_shared`, `scenario_without_package` | a package has no scenario, an unfinished one, or only scenarios that other packages list too; or a scenario belongs to no package. A shared scenario may support a package, but each needs at least one of its own |
| `package_scenario_missing` | a scenario that the record, a merged package PR or an issue that this PR closes declares is not listed |
| `package_scenario_unlisted` | the body names an `@verify` id outside the list; the engine would want a result for it too |
| `record_out_of_date` | the published record is older than the last change to the project, or lacks a project or packages that the plan has |
| `rollup_scenario_unproven` | a listed scenario did not run, or did not pass, at the PR head |

A cancelled package leaves the scope by a change request and a new approved scope baseline.

**Sync of main into a tranche.** Cut `sync/<n>-main` from the tranche branch, run
`git merge origin/main`, push it and open the PR. Merge it with a merge commit. Only the tranche takes in
`main`; a project takes in its tranche and a package its project. The `branch-model` job
runs `sync_main.py`, which refuses:

| Refusal | What is wrong |
|---|---|
| `sync_foreign_commit` | a commit that is not a merge is neither on `main` nor in the tranche |
| `sync_unreviewed_change` | a file differs from a clean merge although `main` and the tranche do not conflict there |
| `sync_conflict_marker` | a conflict was committed without being resolved |
| `sync_base_behind`, `sync_nothing_of_main` | the branch lacks the newest commit of the tranche, or brings nothing |
| `wrong_base`, `sync_tranche_mismatch` | it does not go into the tranche that its name gives |

A file that did conflict is accepted and printed as a warning, because a person chose its content: the
reviewer reads those files. The repository and the rules on `tranche/**` allow merge commits for this
since 2026-12-31; every other PR into a tranche is squashed. The rules cannot
allow the method for one kind of PR only, so squash for a project PR is then a rule without a check. A
project PR merged the other way still passes `receipt`, which compares the trees.

**Receipts.** No workflow runs on the merge commit of a project PR. The rules on `tranche/**` allow a
merge of an up-to-date branch only, so the merge commit holds the tree that CI tested at the PR
head. `receipt` checks that on GitHub: the PR is merged, both trees are equal, and a successful run left
a passing result for every scenario. It refuses otherwise (`receipt_pr_not_merged`,
`receipt_tree_differs`, `receipt_record_missing`, `receipt_scenario_unproven`). Run it soon after the
merge, because GitHub deletes the results of a run after a time. The engine checks the form of a
receipt, not where it came from.

**Transition.** A package PR (`wp/...` → `project/<KEY>`) that was opened before 2026-12-31T11:00:00Z may
still merge under the rules of the day before, and its package is accepted on its own merge commit. The
project PR lists that package too, with the same scenarios. `PACKAGE_PR_UNTIL` in
`scripts/ci/branch_model.py` holds the moment. A later one is refused `package_pr_retired`.
