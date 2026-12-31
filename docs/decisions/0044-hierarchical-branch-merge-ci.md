# 0044 — Hierarchical branch/merge CI: a tranche is a long-living branch, a project is a long-living branch, a project is one PR

**Status:** Accepted · Date: 2026-12-27 · Issue: #4184 · Adoption: 2026-12-29 (owner direction)
Supersedes: ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` where they conflict: the delivery unit is the project (one PR per project), and its work packages are commits or nested `task` issues inside the project's one PR.
- **Adoption:** accepted 2026-12-29 by owner direction, which adopted the 2026-12-28 "project = one PR" model and settled the four previously open owner decisions (§ Adoption record (2026-12-29)).
- **Scope:** the delivery branch/merge model in `docs/plans/hierarchical-branch-merge-ci.md`, the
  pure resolver `scripts/ci/branch_model.py` and its offline harness
  `scripts/ci/tests/branch_model.sh`.
- **Builds on:** ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` (work-package lineage,
  task = issue or commit, per-scenario receipts); ADR 0043's per-work-package PR rule is
  superseded where it conflicts with the project = one PR model below.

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
- **Owner direction 2026-12-28 (adopted here 2026-12-29):** **a project is one PR.** The delivery unit
  is the project: one non-draft PR `project/<KEY>` → `tranche/<n>-<slug>`; its work packages are
  commits (or nested `task` issues) inside that PR; a work package never gets its own PR;
  `wp/<project-key>-<wp8>-<slug>` branches may be merged locally into `project/<KEY>` with no PR
  of its own.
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
in the **2026-12-28 "project = one PR" model**:

```
main                              ← receives completed tranches only (merge queue, HEADGREEN/build-1)
└── tranche/<n>-<slug>            ← long-living; one per authorised tranche; base of its projects
    └── project/<KEY>             ← long-living; one per project; the project's ONE PR targets its tranche
        └── wp/<project-key>-<wp8>-<slug>   ← work-package branch; merged locally into project/<KEY>, no PR of its own
            └── task commits      ← commits or nested task issues, never a branch or PR
```

1. **Branch topology and PR target.**
   - `tranche/<n>-<slug>` (e.g. `tranche/2-tranche-2`) is cut from `main` when the tranche is the
     unique authorised active tranche (or when a closed tranche is being assembled for its single
     final merge). Its roll-up PR targets `main`.
   - `project/<KEY>` (e.g. `project/T1`, the project key from the programme record) is cut from the
     tranche branch of the project's tranche. **A project has ONE non-draft PR
     `project/<KEY>` → `tranche/<n>-<slug>`**, carrying `Rolls-up: project <KEY>`
     (`project_tranche_mismatch` otherwise).
   - **A work package never gets its own PR.** Work packages are commits (or nested `task`
     issues) inside the project's one PR. A `wp/<project-key>-<wp8>-<slug>` branch (ADR 0043
     branch name, unchanged) may be merged locally into `project/<KEY>` (fetch, merge, push) with
     **no PR of its own**. This supersedes the 2026-12-27 rule that a `wp/...` branch opened a PR
     into `project/<KEY>`: that wp-PR-into-project layer is replaced by commits-into-project
     (owner direction 2026-12-28).
   - A `task/...` branch is refused (`task_branch_forbidden`); a task is a commit on the project's
     PR branch or a nested `task` issue closed by the project PR (`task_pr_forbidden`), never a
     branch or PR of its own.
   - Legacy `issue/<n>-<slug>` lanes (in flight before 2026-12-27) keep targeting `main`.
2. **Roll-up ladder and acceptance.** A task is done when its commit is on the work-package /
   project branch and its local check passed. A **work package is accepted** when its commits are
   on `project/<KEY>` (inside the project's one PR) and the per-scenario receipts exist at the
   acceptance/merge SHA (ADR 0043 `work_package_acceptance/v1`). A **project is complete** when
   every work package in its scope (the accepted scope baseline when present, else all its WBS
   work packages) is `accepted`; its branch then merges into the tranche branch with its one
   project PR carrying `Rolls-up: project <KEY>`. A **tranche is complete** when every project in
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
   loop. The project's one PR (`project/<KEY>` → `tranche/<n>-<slug>`) runs one `ci-public`
   `pull_request` suite against the tranche branch (the nine required contexts plus `branch-model`
   for the roll-up), has **no merge queue**, requires the branch to be up to date and merges by
   squash; each work package in it is a commit, not a second PR. A tranche→main PR runs one
   `pull_request` suite plus the `branch-model` check and the existing main merge queue
   (HEADGREEN/build-1 target) and one push-to-main validation. `project/**` and `tranche/**` get
   no push CI (they move only by merged roll-up PRs). The CI budget maps per level: project = 1
   PR run (+1 fix), tranche = 1 PR run + 1 `merge_group` (+1 fix) + 1 push-main. Per-PR concurrency
   supersession is unchanged.
5. **No PR-as-commit.** A task never opens its own branch or PR (`task_branch_forbidden`,
   `task_pr_forbidden`); a work package never gets its own PR; a project has exactly one PR, and a
   second PR for the same project — or naming the same `wp:<uuid>` — is refused
   `duplicate_work_package_pr`. A defect found mid-flight is another commit on the same branch.
   Session guidance (skills and `03-DELIVERY.md`) states that a PR is a unit of delivery, never a
   commit.
6. **Interaction with existing rules.** ADR 0043's work-package identity (anchor issue
   `work-package` + `wp:<uuid>`, `wp/<project-key>-<wp8>-<slug>` branch name, task = issue or
   commit, BDD artefacts, `work_package_acceptance/v1` receipts) is retained; its
   per-work-package PR rule and its per-work-package lineage rules are superseded where they
   conflict with the project = one PR model. The main ruleset (nine contexts + merge queue) is
   retained and applies to tranche→main PRs. New rulesets for `project/**` and `tranche/**`
   carry the same nine contexts plus `branch-model`, strict up-to-date, squash-only, no merge
   queue; they are created by an ops step at the A4 boundary (settled 2026-12-29). The hooks and
   `scripts/ci/branch_model.py` still encode the superseded 2026-12-27 `wp/...` PR-into-project
   target until the enforcement follow-up lands; re-wiring them is separate work.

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
6. **A PR per work package into `project/<KEY>` (the 2026-12-27 layer).** Superseded by the
   2026-12-28 owner direction "project = one PR": a work package still paid a PR run against its
   project branch and a per-WP PR body; its work packages are commits inside the project's one PR
   instead, and a `wp/...` branch merges locally into `project/<KEY>`.

## Consequences

- `main` receives at most one merge per completed tranche (14 in the A3 plan) instead of one per
  work package (294); the main queue and main push validation drop accordingly.
- Each project pays one `pull_request` suite against its tranche branch and no `merge_group`
  run; the main validation is paid once per tranche. Work packages land as commits inside the
  project's one PR, never as their own PR.
- Final feedback of integration on `main` is delayed until the tranche completes — accepted by
  the owner direction.
- The pure resolver `scripts/ci/branch_model.py` implements the topology, target, roll-up, order
  and CI-plan rules offline; `scripts/ci/tests/branch_model.sh` (BM.1–BM.8) proves them. It still
  encodes the superseded 2026-12-27 `wp/...` PR-into-project target; re-wiring it to the
  project = one PR model is a recorded follow-up.
- Workflow, hook and ruleset changes are listed with the exact change each needs in the design
  doc §7 and deferred to the next unit so they do not collide with the in-flight CI-budget
  (#3832) and hooks (#4166) lanes.
- In-flight legacy lanes keep the current protocol (forward-only).

## Gap list (summary; full table in the design doc §7)

| # | Area | Change | Status in this unit |
|---|---|---|---|
| G1 | Branch shapes | `tranche/<n>-<slug>`, `project/<KEY>`, `wp/...`, `main`, legacy `issue/...`; `task/...` refused | **Implemented** in `scripts/ci/branch_model.py` |
| G2 | PR target | `project/<KEY>` → its tranche with `Rolls-up: project <KEY>`; `tranche/<n>-<slug>` → `main`; `wp/...` merges locally into `project/<KEY>` with no PR (`wrong_base`, `project_tranche_mismatch`) | Resolver implemented for the 2026-12-27 wp-PR layer; re-wire to commits-into-project is follow-up |
| G3 | Roll-up ladder | project complete → tranche; tranche complete → main; `Rolls-up:` marker | **Implemented** (pure) |
| G4 | Order | WP `needs`, project `needs`, tranche `depends_on_tranches`, active tranche, ready list | **Implemented** (pure) |
| G5 | CI plan | per-level plan: project PR is the one PR, no merge queue below `main` | **Implemented** (pure); workflow edits deferred |
| G6 | Workflows | `ci-public.yml`, `preflight.yml`, `merge-flow.yml`/`merge_flow.py` | Deferred (next unit; #3832 in flight) |
| G7 | Hooks | `block-unissued-pr.py`, `block-pr-flags.py`, claim/cap hooks, `pr_contract.py` | Deferred (next unit; #4166 in flight); still read `wp/...` as a PR head |
| G8 | Rulesets | `project/**` and `tranche/**` rulesets | Ops step at the A4 boundary (settled 2026-12-29) |
| G9 | Docs | `03-DELIVERY.md` § integration branch policy, `conveyor-ci-flow` skill | Updated (skills 2026-12-28; ADR/plans 2026-12-29) |

## Adoption record (2026-12-29)

The owner direction of 2026-12-29 adopted ADR 0044 and the 2026-12-28 "project = one PR" model
recorded in § Decision, and settled the four previously open owner decisions:

1. **Branch names — as proposed:** `tranche/<n>-<slug>`, `project/<KEY>` and
   `wp/<project-key>-<wp8>-<slug>`. The tranche number and the project key are load-bearing; the
   slug is illustrative.
2. **No merge queue below `main`:** strict up-to-date + squash merge below `main`; the main merge
   queue (HEADGREEN/build-1 target) applies only to tranche→main PRs.
3. **Rulesets:** the `project/**` and `tranche/**` rulesets are created by an ops step at the A4
   boundary, not by automation in a PR.
4. **Adoption signer:** the programme owner signs the ADR adoption (owner direction,
   2026-12-29).

The 2026-12-28 owner direction "project = one PR" is part of the adopted decision: a project has
one non-draft PR `project/<KEY>` → `tranche/<n>-<slug>` carrying `Rolls-up: project <KEY>`;
work packages are commits (or nested `task` issues) inside the project's one PR and never get
their own PR; `wp/<project-key>-<wp8>-<slug>` branches may be merged locally into `project/<KEY>`
with no PR of their own; a tranche roll-up PR `tranche/<n>-<slug>` → `main` carries
`Rolls-up: tranche <n>`.
