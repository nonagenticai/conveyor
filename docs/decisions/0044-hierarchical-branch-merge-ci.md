# 0044 — Hierarchical branch/merge CI: a tranche is a long-living branch, a project is a long-living branch, a work package is one PR

**Status:** Accepted · Date: 2026-12-27 · Issue: #4184 · Adoption: 2026-12-29 (owner direction)
Supersedes: ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` where they conflict: a work-package PR targets its project branch and not `main`.
- **Amended:** 2026-12-30 by owner decision (#4626). Every work package has its own PR, `wp/...` → `project/<KEY>`, and is accepted on the merge commit of that PR. This replaced the model of 2026-12-28, in which work packages were commits inside a single project PR (§ Amendment).
- **Adoption:** accepted 2026-12-29 by owner direction, which adopted the 2026-12-28 "project = one PR" model and settled the four previously open owner decisions (§ Adoption record (2026-12-29)).
- **Scope:** the delivery branch/merge model in `docs/plans/hierarchical-branch-merge-ci.md`, the
  pure resolver `scripts/ci/branch_model.py` and its offline harness
  `scripts/ci/tests/branch_model.sh`.
- **Builds on:** ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` (work-package lineage,
  task = issue or commit, per-scenario receipts); ADR 0043's per-work-package PR rule is
  kept, with the project branch as its target.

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
- **Owner direction 2026-12-28 (adopted 2026-12-29, replaced 2026-12-30):** a project was one PR and
  its work packages were commits inside it. § Amendment says why that could not work.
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
with one PR per work package:

```
main                              ← receives completed tranches only (merge queue, HEADGREEN/build-1)
└── tranche/<n>-<slug>            ← long-living; one per authorised tranche; base of its projects
    └── project/<KEY>             ← long-living; one per project; its roll-up PR targets its tranche
        └── wp/<project-key>-<wp8>-<slug>   ← work-package branch; its own PR targets project/<KEY>
            └── task commits      ← commits or nested task issues, never a branch or PR
```

1. **Branch topology and PR target.**
   - `tranche/<n>-<slug>` (e.g. `tranche/2-tranche-2`) is cut from `main` when the tranche is the
     unique authorised active tranche (or when a closed tranche is being assembled for its single
     final merge). Its roll-up PR targets `main`.
   - `project/<KEY>` (e.g. `project/T1`, the project key from the programme record) is cut from the
     tranche branch of the project's tranche. It moves only by merged work-package PRs. When it is
     complete, one roll-up PR `project/<KEY>` → `tranche/<n>-<slug>` follows, carrying `Rolls-up: project <KEY>`
     (`project_tranche_mismatch` otherwise).
   - **Every work package has its own PR**, `wp/<project-key>-<wp8>-<slug>` → `project/<KEY>`
     (`wrong_base` otherwise), squash-merged. One project has one open PR at a time: the next
     work package opens its PR after the previous one has merged. A merged PR blocks only a repeat
     of the same work: the same package may have another PR when it closes an open issue that the
     merged PR did not close (`duplicate_work_package_pr` otherwise).
   - **A roll-up counts accepted packages in the newest published record**, not in the snapshot its
     branch pins: a package is accepted after its PR merged. `scripts/ci/live_record.py` reads that
     record and refuses one that `publish-pack.yml` did not publish from `main`.
   - A `task/...` branch is refused (`task_branch_forbidden`); a task is a commit on the work-package
     branch or a nested `task` issue closed by the work-package PR (`task_pr_forbidden`), never a
     branch or PR of its own.
   - Legacy `issue/<n>-<slug>` lanes (in flight before 2026-12-27) keep targeting `main`.
2. **Roll-up ladder and acceptance.** A task is done when its commit is on the work-package
   branch and its local check passed. A **work package is accepted** when its PR is merged into
   `project/<KEY>` and a receipt per scenario exists at that merge commit (ADR 0043
   `work_package_acceptance/v1`: PR number, merge SHA, scenarios). A **project is complete** when
   every work package in its scope (the accepted scope baseline when present, else all its WBS
   work packages) is `accepted`; its branch then merges into the tranche branch with a
   roll-up PR carrying `Rolls-up: project <KEY>`. A **tranche is complete** when every project in
   it is complete and every `depends_on_tranches` prerequisite is complete; its branch then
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
   loop. A work-package PR and a project
   roll-up PR each run one `ci-public` `pull_request` suite against their base branch, have **no
   merge queue**, must be up to date and merge by squash. `scenario-attest` proves the scenarios of
   the issues a work-package PR closes, and of every package on record in a roll-up
   (`scripts/ci/rollup_scenarios.py`). A tranche→main PR runs one
   `pull_request` suite plus the `branch-model` check and the existing main merge queue
   (HEADGREEN/build-1 target) and one push-to-main validation. `project/**` and `tranche/**` get
   no push CI (they move only by merged roll-up PRs). The CI budget maps per level: work package = 1
   PR run (+1 fix), project = 1 PR run (+1 fix), tranche = 1 PR run + 1 `merge_group` (+1 fix) + 1 push-main. Per-PR concurrency
   supersession is unchanged.
5. **No PR-as-commit.** A task never opens its own branch or PR (`task_branch_forbidden`,
   `task_pr_forbidden`). A second open PR for the same project, or for a `wp:<uuid>` whose work has
   been delivered, is refused `duplicate_work_package_pr`. A defect found before the merge is
   another commit on the same branch.
   Session guidance (skills and `03-DELIVERY.md`) states that a PR is a unit of delivery, never a
   commit.
6. **Interaction with existing rules.** ADR 0043's work-package identity (anchor issue
   `work-package` + `wp:<uuid>`, `wp/<project-key>-<wp8>-<slug>` branch name, task = issue or
   commit, BDD artefacts, `work_package_acceptance/v1` receipts) and its one PR per work package are retained;
   only the base branch of that PR differs. The main ruleset (nine contexts + merge queue) is
   retained and applies to tranche→main PRs. New rulesets for `project/**` and `tranche/**`
   carry the same nine contexts plus `branch-model`, strict up-to-date, squash-only, no merge
   queue; they are created by an ops step at the A4 boundary (settled 2026-12-29). The hooks,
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
4. **Merge commits for the roll-ups.** Rejected: the repository disallows merge commits
   (`allow_merge_commit=false`) and allows squash; squash gives one commit per work package on the
   project branch and one per project on the tranche branch, and one per tranche on `main`.
5. **A PR per task.** Rejected: that is the PR-as-commit anti-pattern the owner direction forbids.
6. **One PR per project, with its work packages as commits (the model of 2026-12-28).** Replaced on
   2026-12-30, see § Amendment.

## Consequences

- `main` receives at most one merge per completed tranche (14 in the A3 plan) instead of one per
  work package (294); the main queue and main push validation drop accordingly.
- Each project pays one `pull_request` suite per work package and one for its roll-up, and no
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
| G2 | PR target | `project/<KEY>` → its tranche with `Rolls-up: project <KEY>`; `tranche/<n>-<slug>` → `main`; `wp/...` → `project/<KEY>` (`wrong_base`, `project_tranche_mismatch`) | **Implemented** |
| G3 | Roll-up ladder | project complete → tranche; tranche complete → main; `Rolls-up:` marker | **Implemented** (pure) |
| G4 | Order | WP `needs`, project `needs`, tranche `depends_on_tranches`, active tranche, ready list | **Implemented** (pure) |
| G5 | CI plan | per-level plan, no merge queue below `main` | **Implemented** (pure); workflow edits deferred |
| G6 | Workflows | `ci-public.yml`, `preflight.yml`, `merge-flow.yml`/`merge_flow.py` | Deferred (next unit; #3832 in flight) |
| G7 | Hooks | `block-unissued-pr.py`, `block-pr-flags.py`, claim/cap hooks, `pr_contract.py` | **Implemented**; `wp/...` is a PR head |
| G8 | Rulesets | `project/**` and `tranche/**` rulesets | Ops step at the A4 boundary (settled 2026-12-29) |
| G9 | Docs | `03-DELIVERY.md` § integration branch policy, `conveyor-ci-flow` skill | Updated (skills 2026-12-28; ADR/plans 2026-12-29) |

## Adoption record (2026-12-29)

The owner direction of 2026-12-29 adopted ADR 0044, then with the "project = one PR" model (since
replaced), and settled the four previously open owner decisions:

1. **Branch names — as proposed:** `tranche/<n>-<slug>`, `project/<KEY>` and
   `wp/<project-key>-<wp8>-<slug>`. The tranche number and the project key are load-bearing; the
   slug is illustrative.
2. **No merge queue below `main`:** strict up-to-date + squash merge below `main`; the main merge
   queue (HEADGREEN/build-1 target) applies only to tranche→main PRs.
3. **Rulesets:** the `project/**` and `tranche/**` rulesets are created by an ops step at the A4
   boundary, not by automation in a PR.
4. **Adoption signer:** the programme owner signs the ADR adoption (owner direction,
   2026-12-29).

## Amendment (2026-12-30, #4626)

The owner decided on 2026-12-30 that every work package has its own PR into its project branch and
is accepted on the merge commit of that PR. No check became looser.

**Why.** Under the model of 2026-12-28 a project could never finish. The engine accepts a work package
only on a *merged* PR that names it, with a receipt per scenario at that merge commit. The project
roll-up may merge only when every work package is accepted. With the packages inside that same
roll-up, each waited for the other.

**The way of a work package to `main`:**

1. `wp/<project-key>-<wp8>-<slug>` → `project/<KEY>`: closes its issues and proves their scenarios.
   Squash-merge.
2. The work package is accepted in the programme record on that PR and merge commit.
3. The next work package of the project follows, one open PR at a time.
4. The record with that acceptance is published by `publish-pack.yml`.
5. `project/<KEY>` → `tranche/<n>-<slug>` with `Rolls-up: project <KEY>`, when every package in the
   approved scope baseline is accepted. A cancelled package leaves the scope by a change request and
   a new approved baseline.
6. `tranche/<n>-<slug>` → `main` with `Rolls-up: tranche <n>`, when every project is complete.
