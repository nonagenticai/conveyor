# 0044 — Hierarchical branch/merge CI: a tranche is a long-living branch, a project is a long-living branch, a work package is one PR

**Status:** Proposed · Date: 2026-12-27 · Issue: #4184
- **Adoption:** owner direction 2026-12-27; adoption decision requested on § Open owner decisions.
- **Scope:** the delivery branch/merge model in `docs/plans/hierarchical-branch-merge-ci.md`, the
  pure resolver `scripts/ci/branch_model.py` and its offline harness
  `scripts/ci/tests/branch_model.sh`.
- **Builds on:** ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` (a work package is one
  PR, a task is an issue or commit, the CI budget is per work package).

## Context (measured 2026-12-26..27)

- **ADR 0043 measured the cost of the one-PR-to-main model it introduced:** in the window
  2026-12-22..26, `ci-public` ran 1,138 times for 35,557 run-minutes; `preflight` 1,051 runs /
  14,079 minutes; total 62,073 workflow-minutes for 182 merged PRs (≈ 341 per merge). 288
  `merge_group` runs validated 182 merges under ALLGREEN/build-3. PR created → merged median
  **3.0 h**, p90 **12.2 h**, max 52.1 h; only 28 of 182 merged within one hour.
- **Every work-package PR targets `main`.** It waits in the single main merge queue behind every
  other project's PRs, and each merge triggers main validation (and image builds). With ADR 0043's
  one PR per work package this is still one queue entry per WP: the queue serialises projects that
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
- **The order is derivable from the record.** `docs/plans/architecture/a3-remediation-plan.json`
  carries 14 tranches (0–13), 80 projects, 294 work packages, 3,155 typed `needs` edges between
  work packages and 203 project dependency edges (`dependencies.edges`), plus each tranche's
  `depends_on_tranches`. The existing pure rules in `scripts/ci/work_package_lineage.py` and
  `scripts/ci/sequencing.py` already enforce the unique active tranche, the accepted scope
  baseline and WP `needs`.
- **What exists now:** `scripts/ci/work_package_lineage.py:parse_branch` recognises only
  `wp/<project-key>-<wp8>-<slug>` and legacy `issue/<n>-<slug>`; `docs/plans/03-DELIVERY.md`
  still says "`main` is the single integration branch" and "long-lived tranche or project branches
  are not the default"; no roll-up rule, no tranche/project branch shape, no per-level CI plan.

## Decision

Adopt a three-level branch hierarchy under `main` with one roll-up ladder and a per-level CI plan:

```
main                              ← receives completed tranches only (merge queue, HEADGREEN/build-1)
└── tranche/<n>-<slug>            ← long-living; one per authorised tranche; base of its projects
    └── project/<KEY>             ← long-living; one per project; base of its work packages
        └── wp/<project-key>-<wp8>-<slug>   ← one PR into project/<KEY>; tasks are commits on it
```

1. **Branch topology and PR target.**
   - `tranche/<n>-<slug>` (e.g. `tranche/2-tranche-2`) is cut from `main` when the tranche is the
     unique authorised active tranche (or when a closed tranche is being assembled for its single
     final merge). Its PR target is `main`.
   - `project/<KEY>` (e.g. `project/T1`, the project key from the programme record) is cut from the
     tranche branch of the project's tranche. Its PR target is that tranche branch
     (`project_tranche_mismatch` otherwise).
   - `wp/<project-key>-<wp8>-<slug>` (ADR 0043, unchanged) is cut from `project/<KEY>` and its
     **one** PR targets `project/<KEY>` — never `main` (`wrong_base`).
   - A `task/...` branch is refused (`task_branch_forbidden`); a task is a commit on the
     work-package branch.
   - Legacy `issue/<n>-<slug>` lanes (in flight before 2026-12-27) keep targeting `main`.
2. **Roll-up ladder and acceptance.** A task is done when its commit is on the work-package branch
   and its local check passed. A **work package is accepted** when its PR merges into
   `project/<KEY>` and the per-scenario receipts exist at the merge SHA (ADR 0043
   `work_package_acceptance/v1`). A **project is complete** when every work package in its scope
   (the accepted scope baseline when present, else all its WBS work packages) is `accepted`; its
   branch then merges into the tranche branch with a roll-up PR carrying `Rolls-up: project <KEY>`.
   A **tranche is complete** when every project in it is complete and every `depends_on_tranches`
   prerequisite is complete; its branch then merges into `main` with a roll-up PR carrying
   `Rolls-up: tranche <n>`. `main` only receives completed tranches; that single final feedback is
   the deliberate delay the owner direction accepts.
3. **Order of execution.** The A3 `needs` edges fix the order: a work package is ready only when
   every `needs` prerequisite is accepted; a project is admitted only when it is in the unique
   active tranche (when one is in force) and its project-level `needs` prerequisites are complete;
   a tranche's `depends_on_tranches` prerequisites must be complete. The order is derived
   deterministically (topological sort, tie-break position then id), never hand-maintained; a
   change is a record write (A3 re-baseline / change control), not a branch edit.
4. **CI per level.** Task commits push to `wp/**` and run only the free `preflight.yml` compile
   loop. A work-package PR runs one `ci-public` `pull_request` suite against the project branch
   (the nine required contexts), has **no merge queue**, requires the branch to be up to date and
   merges by squash. A project roll-up PR runs one `pull_request` suite plus the `branch-model`
   check, no queue. A tranche→main PR runs one `pull_request` suite plus the `branch-model` check
   and the existing main merge queue (HEADGREEN/build-1 target) and one push-to-main validation.
   `project/**` and `tranche/**` get no push CI (they move only by merged roll-up PRs). The CI
   budget maps per level: WP = 1 PR run (+1 fix), project = 1 PR run (+1 fix), tranche = 1 PR run
   + 1 merge_group (+1 fix) + 1 push-main. Per-PR concurrency supersession is unchanged.
5. **No PR-as-commit.** A task never opens its own branch or PR (`task_branch_forbidden`,
   `task_pr_forbidden`); a work package has exactly one PR (`duplicate_work_package_pr`); a defect
   found mid-flight is another commit on the same work-package branch. Session guidance (skills
   and `03-DELIVERY.md`) states that a PR is a unit of delivery, never a commit.
6. **Interaction with existing rules.** ADR 0043's one PR per work package, task-is-a-commit and
   per-work-package budget are retained; only the PR's base branch changes from `main` to
   `project/<KEY>`. The main ruleset (nine contexts + merge queue) is retained and applies to
   tranche→main PRs. New rulesets for `project/**` and `tranche/**` carry the same nine contexts
   plus `branch-model`, strict up-to-date, squash-only, no merge queue. `wp/**` preflight and the
   existing hooks are kept; the hooks gain the `tranche/`/`project/` shapes and roll-up markers
   (exact list in the design doc §7, deferred to the next unit).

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
4. **Merge commits for the roll-ups.** Rejected: the repository disallows merge commits
   (`allow_merge_commit=false`) and allows squash; squash gives one commit per work package on the
   project branch and one per project on the tranche branch, and one per tranche on `main`.
5. **A PR per task.** Rejected: that is the PR-as-commit anti-pattern the owner direction forbids.

## Consequences

- `main` receives at most one merge per completed tranche (14 in the A3 plan) instead of one per
  work package (294); the main queue and main push validation drop accordingly.
- Each work package pays one `pull_request` suite against its project branch and no `merge_group`
  run; the main validation is paid once per tranche.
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
| G2 | PR target | head→base rule per level (`wrong_base`, `project_tranche_mismatch`) | **Implemented** (pure) |
| G3 | Roll-up ladder | project complete → tranche; tranche complete → main; `Rolls-up:` marker | **Implemented** (pure) |
| G4 | Order | WP `needs`, project `needs`, tranche `depends_on_tranches`, active tranche, ready list | **Implemented** (pure) |
| G5 | CI plan | per-level plan and merge policy | **Implemented** (pure); workflow edits deferred |
| G6 | Workflows | `ci-public.yml`, `preflight.yml`, `merge-flow.yml`/`merge_flow.py` | Deferred (next unit; #3832 in flight) |
| G7 | Hooks | `block-unissued-pr.py`, `block-pr-flags.py`, claim/cap hooks, `pr_contract.py` | Deferred (next unit; #4166 in flight) |
| G8 | Rulesets | `project/**` and `tranche/**` rulesets | Deferred (ops step at the A4 boundary) |
| G9 | Docs | `03-DELIVERY.md` § integration branch policy, `conveyor-ci-flow` skill | Deferred (next unit) |

## Open owner decisions

1. Adopt the branch names `tranche/<n>-<slug>` and `project/<KEY>` (the design's choice; the
   number and key are load-bearing, the slug is illustrative).
2. No merge queue below `main` (strict up-to-date + squash) rather than a per-branch queue.
3. Whether the `project/**` and `tranche/**` rulesets are created by automation or by an ops step
   at the A4 boundary.
4. Who signs the ADR 0044 adoption.
