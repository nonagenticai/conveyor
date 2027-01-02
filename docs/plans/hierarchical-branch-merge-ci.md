# Hierarchical branch/merge CI — tranche branch, project branch with one PR, package and task commits

**Status:** accepted design supporting ADR `0044-hierarchical-branch-merge-ci.md` (accepted 2026-12-29) · Date: 2026-12-27 ·
Issue: #4184 · Owner direction: 2026-12-27, adopted 2026-12-29 (D4), amended by owner decision 2026-12-31 (#4626).

This document is the design evidence for ADR 0044. It defines the branch topology, the roll-up
ladder and what "completed unit of work" means at each level, the order of execution within a
tranche and a project, the CI plan per level, how "PR as commit" is prevented, how the model
interacts with the existing ADR 0043 rules and the exact changes the workflow and hook files
need. The pure resolver `scripts/ci/branch_model.py` and its harness
`scripts/ci/tests/branch_model.sh` (BM.1–BM.8) implement and prove the machine-checkable parts.

**Model (owner decision 2026-12-31): a project is ONE PR**, `project/<KEY>` → `tranche/<n>-<slug>`. It
lists every work package by its full live id, with its scenarios. The packages are accepted on the merge
commit of that PR, and the finished tranche goes into `main`. This replaces the model of 2026-12-30, in
which each package had a PR into the project branch. ADR 0044 § Amendment gives the reason and every
refusal.

## 1. Context (measured 2026-12-26..27)

| Measure | Value | Source |
|---|---:|---|
| `ci-public` runs 2026-12-22..26 | 1,138 (682 pull_request, 288 merge_group, 156 push, 12 dispatch) | ADR 0043 § Context |
| Workflow-minutes / 182 merged PRs | 62,073 (≈ 341 per merge) | ADR 0043 § Context |
| PR created → merged | median 3.0 h, p90 12.2 h, max 52.1 h | ADR 0043 § Context |
| PR branches running `ci-public` more than once | 129 of 262 (49.2%) | ADR 0043 § Context |
| A3 plan tranches / projects / work packages | 14 / 80 / 294 | `docs/plans/architecture/a3-remediation-plan.json` |
| A3 typed `needs` edges (WBS / project) | 3,155 / 203 | same |
| Live required contexts on `main` | nine (`no-private-refs`, `image`, `secret-scan`, `service-image`, `walk-gate`, `web-gate`, `design-pack`, `checks-fast`, `checks`) | classic protection, verified 2026-12-27 |
| Live `main` ruleset | 27178695 `merge_queue`, ALLGREEN/build-3 (HEADGREEN/build-1 target) | ADR 0043 decision 5 |
| Repo merge methods | squash + rebase allowed, merge commit allowed since 2026-12-31 for a sync into a tranche, auto-merge allowed | `repos/nonagenticai/conveyor` settings, 2026-12-31 |

ADR 0043 made a work package one PR and a task a commit, but every work-package PR still targets
`main` and waits in the single main merge queue behind unrelated projects. The owner direction of
2026-12-27 moves the integration points down a level: a tranche is a long-living branch, a project
is a long-living branch under it. That project branch has one PR, into its tranche.

## 2. Branch topology

```
main                                      receives completed tranches only (merge queue)
└── tranche/<n>-<slug>                    long-living; one per tranche (n = tranche number)
    └── project/<KEY>                     long-living; one per project (KEY = project key); rolls up into its tranche
        └── wp/<project-key>-<wp8>-<slug> optional; merged into project/<KEY> without a PR
            └── task commits              commits or nested task issues, never a branch or PR
```

| Branch | Shape (regex) | Cut from / base | PR target | Lifetime |
|---|---|---|---|---|
| `main` | `main` | — | — | permanent |
| tranche | `^tranche/(?P<number>\d+)-(?P<slug>[a-z0-9][a-z0-9-]*)$` | `main` when the tranche is the unique authorised active tranche (or being assembled for its final merge) | `main` (`Rolls-up: tranche <n>`) | the tranche |
| project | `^project/(?P<key>[A-Za-z0-9][A-Za-z0-9._-]*)$` | the tranche branch of the project's tranche in the programme record | its tranche branch (`Rolls-up: project <KEY>`) | the project |
| work package | `^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$` (ADR 0043) | `project/<KEY>` | none (`package_pr_retired`); merged into `project/<KEY>` and pushed | one work package |
| sync | `^sync/(?P<number>\d+)-main$` | the tranche branch, with `origin/main` merged in | its own `tranche/<n>-<slug>`, no issue and no package list | one sync |
| legacy issue | `^issue/(?P<issue>\d+)-(?P<slug>.+)$` | `main` | `main` | grandfathered in-flight |
| task | `^tasks?/` | — | — | **refused** (`task_branch_forbidden`) |

Rules (`scripts/ci/branch_model.py:parse_branch,expected_base,pr_target_gaps,target_verdict`):

- A `project/<KEY>` head must target a `tranche/<n>-...` branch whose number equals the project's
  tranche in the programme record (`project_tranche_mismatch`); without a record only the shape
  is checked.
- A `tranche/<n>-<slug>` head must target `main` (`wrong_base` otherwise).
- A `wp/<KEY>-...` head has no PR (`package_pr_retired`). One opened before 2026-12-31T11:00:00Z may still
  finish into `project/<KEY>` (`wrong_base` otherwise).
- A legacy `issue/<n>-<slug>` head targets `main`; from 31 December 2026 only as an urgent fix
  (`tranche_route_only`, `scripts/ci/pr_route.py`).
- A `task/...` head is refused `task_branch_forbidden`; an unknown shape is refused
  `unknown_branch_shape`.
- `expected_base(head, record)` names the required base for tooling and tests.

Branches are created by the delivery session that owns the roll-up (the project branch when the
project is admitted, the tranche branch when the tranche is admitted); they are never created by
a task. The programme record (`docs/design/data/**`, the A3 plan) is the authority for which
tranche a project belongs to and which tranche is active — not the branch name.

## 3. The roll-up ladder and its acceptance

```
task  --commit-->  work package  --on project/<KEY>, listed in its PR-->  project PR into tranche/<n>-...
      --merged; each listed WP accepted on that merge commit-->  project complete
      --all projects + tranche deps complete-->  tranche complete  --roll-up PR into main-->  main
```

| Level | "Completed unit of work" means | Gate that proves it | Evidence |
|---|---|---|---|
| Task | a commit on the work-package branch (or a nested `task` issue closed by the project PR) | local `scripts/ci/gate-affected.sh` at the commit; `preflight.yml` compile loop on the `wp/**` push | commit SHA; no CI verdict of its own |
| Project PR | its PR lists every work package in the project's scope (the accepted scope baseline when present, else all its WBS work packages), and every listed scenario ran and passed at the PR head | `branch_model.py:rollup_verdict` (`package_missing`, `package_list_empty`, `project_no_work_packages`, `record_out_of_date` …) and `scenario-attest` (`rollup_scenario_unproven`); the PR carries `Rolls-up: project <KEY>` | project PR merged into the tranche branch |
| Work package | the project PR that lists it has merged | the engine: `work_package_acceptance/v1` with a receipt per `@verify` id of that PR at the merge SHA | project PR number + merge SHA + receipts (`rollup_scenarios.py receipt`); project board shows `Accepted` |
| Tranche | every work package of every project of the tranche is `accepted` and every `depends_on_tranches` prerequisite is complete | `branch_model.py:tranche_rollup_gaps` is empty (`tranche_incomplete`, `tranche_dependency_open`, `tranche_dependency_missing`); tranche exit gate (`scripts/check-tranche-exit.py`); roll-up PR body carries `Rolls-up: tranche <n>` | tranche→main PR merged; main receives the tranche |
| Main | a completed tranche has landed | main ruleset: nine required contexts + merge queue (`merge_group` validation) + push-main validation | merge SHA on `main` |

- **PR bodies.** A project PR carries `Rolls-up: project <KEY>`, `Closes #<anchor>` / `Closes #<task>`,
  the four delivery headings and the package list. A tranche PR carries `Rolls-up: tranche <n>` and
  repeats `Closes #<n>`, because GitHub closes an issue only from a
  PR into `main`. `branch_model.py:rollup_marker,rollup_marker_gaps`
  reads and checks the markers (`rollup_marker_missing` when absent or mismatched).
- **Work-package acceptance** keeps ADR 0043's rule: `wbs.update status=accepted` requires the
  typed `work_package_acceptance/v1` record naming the project PR and its merge SHA plus a
  passing receipt for every scenario `@verify` id at that SHA. The roll-up ladder reads
  `accepted` WPs from the record (`wbs_nodes` status), in the newest published record (`scripts/ci/live_record.py`), or an explicit
  override in tests.
- **Scope.** A project's scope for completeness is its accepted scope baseline
  (`project_baselines` kind `scope`, approved, frozen, distinct taker) when present; a work
  package outside the baseline does not belong in the list. Without a baseline every WBS
  work package of the project counts; a project with no work package cannot prove completeness
  (`project_no_work_packages`).
- **The single final feedback.** `main` only receives completed tranches (at most 14 merges in
  the A3 plan instead of 294 work-package merges). Integration is proven progressively on the
  tranche branch (per project); the delay of the final `main`
  feedback is accepted by the owner direction.

## 4. Order of execution within a tranche and a project

The order is **derived from the programme record**, never maintained in a branch:

- **Work packages within a project:** `wbs_dependencies` edges of kind `needs`
  (`from` depends on `to`; `scripts/ci/work_package_lineage.py:wp_needs_edges`, 3,155 edges in
  A3). A work package is ready when every `needs` prerequisite is `accepted`;
  `branch_model.py:ready_work_packages` returns `{ready, blocked}` (a blocked WP names its
  `waiting_on` ids); `topological_order` returns a deterministic Kahn order (tie-break: position,
  then id) and flags a cycle.
- **Projects within a tranche:** project-level `needs` edges (`dependencies.edges` in the A3
  plan, 203 edges; `projects[].meta.depends_on` as a fallback;
  `branch_model.py:project_needs`). A project is admitted when it is in the unique active tranche
  (when the sequencing gate is in force: exactly one tranche in state `authorised`/`in_review`,
  ADR 0043 / `sequencing.py`) and every prerequisite project is complete (`project_dependency_open`,
  `project_dependency_missing`, `sequencing_tranche`).
- **Tranches:** `depends_on_tranches` on the tranche row (A3 plan: tranche n depends on the
  earlier tranches listed). `branch_model.py:tranche_order_gaps` refuses a tranche that is not the
  active one (`tranche_not_active`) or whose prerequisite tranche is not complete
  (`tranche_dependency_open`). `tranche_rollup_gaps` enforces the same dependency at roll-up.

**Parallelism rules.**

- Within a project, every ready work package (no unmet `needs`) may be in flight at once; the
  `needs` graph is the only ordering authority. Two WPs that do not depend on each other may be
  worked in parallel; their branches enter the project branch in any order.
- Across projects in the same tranche, projects whose project-level `needs` are complete may be
  in flight in parallel on their own project branches; their roll-ups into the tranche branch are
  independent.
- Across tranches, only the unique authorised active tranche (when one is in force) may have
  branches and work; a tranche whose `depends_on_tranches` are not complete is refused.
- The global WIP cap and file-disjointness rules (`scripts/ci/wip.py`, `block-over-cap-lane.py`,
  `block-duplicate-pr.py`) still bound how many lanes run at once.

**How the order is maintained.**

- Authority: the programme record — `docs/design/data/msp.json` / `programme.json` (generated
  snapshot) and `docs/plans/architecture/a3-remediation-plan.json` (A3 re-baseline: tranches,
  projects, WBS, 3,155 `needs` edges, 203 project edges). `scripts/ci/sequencing.py` loads the
  record; `branch_model.py` derives the order from it.
- Who updates it: the programme manager / architecture board through the governed record write
  (`scripts/programme-record.py` / `wbs.update` / `project_baselines`), at the A4 re-baseline or
  a change-control decision — never a session editing an order in a branch.
- What changes an edge: a re-baseline decision (A4) or a typed change record; the edge change is
  a record write with the change-control gate, after which the derived order (and the ready
  lists) change automatically. A session that believes an edge is wrong reports it; it does not
  bypass the order (the sequencing gate refuses out-of-order work).
- Commands: `python3 scripts/ci/branch_model.py order --record <path> --project <KEY>` prints the
  ready/blocked work packages, the topological order and the order gaps;
  `--tranche <n>` prints the tranche order gaps.

## 5. CI per level

`scripts/ci/branch_model.py:ci_plan(head, event)` and `merge_policy(head)` encode the table; the
harness BM.7 asserts it.

| Level | Event | What runs | Required contexts | Budget | Merge |
|---|---|---|---|---|---|
| Task commit on `wp/**` | push to the branch (before the PR opens) | `preflight.yml` only: `fmt` + `lint`, no tests, no images | none (no required status) | **free**, not counted | — |
| Work package into `project/<KEY>` | push of the merge | none | — | 0 | merge or commits, no PR |
| Project PR | `pull_request` `project/<KEY>` → `tranche/<n>-<slug>` | `ci-public.yml` `pull_request` suite (`classify`, `checks-early`, `checks-fast`, affected `checks-shard`, `checks-doc`, `policy` incl. DCO, `design-pack`, `secret-scan`, `no-private-refs`, `pr-contract`, `scenario-attest`; the `web` and `walk` suites do not run, #4848) + `branch-model` roll-up check (`rollup_verdict`) | nine; `checks` holds `branch-model` | **1 PR run + at most 1 fix run** | squash; **no merge queue**; strict up-to-date; the PR run validates the merged tree |
| Project merge | into `tranche/<n>-<slug>` | none extra | — | 0 | squash on green PR (up to date) |
| Sync of main | `pull_request` `sync/<n>-main` → `tranche/<n>-<slug>` | `ci-public.yml` `pull_request` suite + `branch-model` with `sync_main.py` | nine; `checks` holds `branch-model` | 1 PR run | **merge commit**; no merge queue; strict up-to-date |
| Tranche roll-up | `pull_request` `tranche/<n>-<slug>` → `main` | `ci-public.yml` `pull_request` suite + `branch-model` roll-up check + tranche exit gate | nine; `checks` holds `branch-model` | **1 PR run + at most 1 fix run** | main merge queue (HEADGREEN/build-1 target), squash |
| Tranche merge | `merge_group` on `main` | one `merge_group` validation of the queued tree | the nine (queue-effective five) | **1 merge_group run** | queue squash onto `main` |
| Main | `push: main` | existing main validation with proven-push skip; an unproven push runs the full suite (#4845) | the nine | 1 push run | — |
| `project/**`, `tranche/**` | push | **none** | — | 0 | — |

**Why this removes waiting and repeated full suites.**

- A project waits for no other project, and its packages do not wait for each other's CI runs.
  The main queue only sees one entry per completed tranche.
- The `pull_request` suite runs on the PR's merge ref (base + head); with a strict up-to-date
  branch and a squash merge the merged tree equals the validated tree, so no `merge_group` run is
  needed below `main`. That is the difference from ADR 0043's "one PR run + one merge_group run
  per WP".
- Task commits pay only the free preflight compile loop; no suite runs per commit.
- **Supersession:** the `pull_request` concurrency group is per PR ref with `cancel-in-progress`
  (live: #3832/`ci-public.yml`); a fix push supersedes the previous PR run. `push`/`merge_group`
  runs are never cancelled (existing rule). `wp/**` is the preflight trigger (#3832 in flight).
- **Budget mapping.** Per work package: no PR run. Per project: 1 PR run (+1 fix). Per tranche: 1 PR run (+1 fix) + 1
  `merge_group` + 1 push-main. No push run on `project/**` or `tranche/**`. A red twice stops the
  lane (blocked + handoff), never a CI probe.
- **Required contexts.** The nine context names are unchanged so `ci-public.yml`, `pr_state.py`
  and `merge_proven.py` keep working. No ruleset names `branch-model`. `checks`, which `main` and
  `tranche/**` require, needs that job and refuses a project or tranche PR on which it did not run and
  pass (`scripts/ci/pr_checks_verdict.py`); any other PR may skip it. `branch-model` is not a required
  context of its own on `main`, because it does not run in the merge queue. The main ruleset is
  unchanged.

## 6. Preventing "PR as commit"

- **A task is a commit on the work-package branch** (or a nested `task` issue closed by the
  project PR). A `task/...` branch head is refused `task_branch_forbidden`; a PR whose body
  closes a `task` issue is refused `task_pr_forbidden` (`branch_model.py:task_pr_gaps`, and
  `work_package_lineage.py:lineage_verdict` for the full contract). A defect or follow-up found
  mid-flight is another commit on the same branch.
- **One PR per project.** A second open PR for the same project, or for the same `wp:<uuid>`, is refused
  `duplicate_work_package_pr` (`work_package_lineage.py:multiplicity_gaps`), and a new PR from a `wp/`
  branch `package_pr_retired`. After the merge the same work may have another PR only when it closes an
  open issue the merged PR did not close.
- **Session guidance.** `docs/plans/03-DELIVERY.md` § The PR — exactly one, the `issue-deliver`
  and `conveyor-ci-flow` skills, and `CLAUDE.md` state: a PR is a unit of delivery (a
  project, a tranche), never a commit; never open a PR per small change; fix on the same
  branch. The hooks (`block-unissued-pr.py`, `block-pr-flags.py`) enforce the shape at PR
  creation.
- **Measured anti-pattern this prevents:** ADR 0043 measured 40 issues closed by more than one
  merged PR (41 extra PRs), 29 issues reusing an `issue/<n>-*` branch prefix for a second PR, and
  2.6 `ci-public` PR runs per branch; every such PR was a commit wearing a PR.

## 7. Interaction with existing rules and the exact changes needed

| Existing rule | Interaction | Change needed | File |
|---|---|---|---|
| ADR 0043 work-package lineage | the identity is retained; a package has no PR of its own, a task is a commit or nested issue | the project PR lists the packages | `scripts/ci/branch_model.py`, `scripts/ci/pr_contract.py` (done) |
| ADR 0043 HEADGREEN/build-1 main queue | retained on `main`; not applied below `main` | none (ruleset 27178695 / #2917) | — |
| `main` branch protection (nine contexts) | retained for tranche→main PRs | none | — |
| `wp/**` preflight trigger | retained | none here (#3832 in flight) | `.github/workflows/preflight.yml` |
| `ci-public.yml` triggers | `pull_request` already fires for any base; `merge_group` only fires where a merge queue exists (`main`) | add a `branch-model` job/step for PRs whose base is `project/**`/`tranche/**` (target + roll-up check) emitting the `branch-model` check run; `classify`/shards unchanged; document the base-aware plan | `.github/workflows/ci-public.yml` |
| `merge-flow.yml` / `scripts/ci/merge_flow.py` | the sweep currently checks conflicts against `main` and enqueues on `main` only | check conflicts against each PR's `baseRefName`; enqueue only for base `main` (lower levels merge directly on green, no queue) | `.github/workflows/merge-flow.yml`, `scripts/ci/merge_flow.py` |
| `block-unissued-pr.py` | checks the head and base of a new PR | accept `project/<KEY>` → `tranche/...` and `tranche/...` → `main` with their markers; refuse `wp/...`, `project/` → `main` and `task/...` (done) | `.claude/hooks/block-unissued-pr.py` |
| `block-pr-flags.py` | denies `gh pr merge --squash` everywhere (main is a queue repo) | allow `--squash` when the PR base is not `main` (project/tranche roll-ups squash); keep denying on `main`; keep `--draft`/`--delete-branch` denied | `.claude/hooks/block-pr-flags.py` |
| `block-unready-claim.py` / `block-over-cap-lane.py` | claim hooks for `issue/` (`wp/` via #4166) | `project/...`/`tranche/...` branch creation is a roll-up action, not a unit claim: admit when the record says the project/tranche is active (or the branch exists); exclude them from the WIP lane count | `.claude/hooks/block-unready-claim.py`, `.claude/hooks/block-over-cap-lane.py` |
| `block-duplicate-pr.py` (global) | one PR per unit | allow roll-up PRs (`project/...`, `tranche/...`) as distinct units | `~/.claude/hooks/block-duplicate-pr.py` |
| `claim-before-branch.py` (global) | a new branch needs a pushed claim | admit `project/...`/`tranche/...` creation when the parent branch exists / record admits it | `~/.claude/hooks/claim-before-branch.py` |
| `scripts/ci/board.py --claim-check` | unit/WP claim | add project/tranche order via `branch_model.order_verdict` | `scripts/ci/board.py` |
| `scripts/ci/pr_contract.py` | issue-linked PR contract | base-aware path for project and tranche PRs (delegate to `branch_model.rollup_verdict`) | `scripts/ci/pr_contract.py` |
| `scripts/ci/sequencing.py` | loads the sequencing record | expose `project_needs`/`tranche_order_gaps` via `branch_model` | `scripts/ci/sequencing.py` |
| `03-DELIVERY.md` § integration branch policy | states the accepted ADR 0044 hierarchy (replacing "`main` is the single integration branch / long-lived tranche or project branches are not the default") | state the hierarchy, the roll-up ladder, the order and the per-level CI budget | `docs/plans/03-DELIVERY.md` (updated 2026-12-31) |
| `conveyor-ci-flow` skill / `CLAUDE.md` | "Integration branch policy" / role line | updated to the hierarchy (2026-12-31) | `.claude/skills/conveyor-ci-flow/SKILL.md`, `CLAUDE.md` |
| rulesets (GitHub, not a file) | new rulesets `project/**` and `tranche/**`: `pull_request` rule, required checks nine (`checks` holds `branch-model`), strict up-to-date, squash (and a merge commit on `tranche/**`, for a sync), **no** `merge_queue` rule; restrict updates to the automation | created by an ops step at the A4 boundary (settled 2026-12-29) | GitHub repository rulesets |

## 8. Implemented in this unit vs deferred

**Implemented (new, uncontested files + one additive fixture line):**

- `docs/decisions/0044-hierarchical-branch-merge-ci.md` — this ADR.
- `docs/plans/hierarchical-branch-merge-ci.md` — this design.
- `scripts/ci/branch_model.py` — pure resolver and contract: `parse_branch`, `expected_base`,
  `pr_target_gaps`, `target_verdict`, `rollup_marker`, `rollup_marker_gaps`,
  `project_work_packages`, `project_rollup_gaps`, `tranche_dependency_gaps`,
  `tranche_rollup_gaps`, `rollup_verdict`, `project_needs`, `ready_work_packages`,
  `topological_order`, `project_order_gaps`, `tranche_order_gaps`, `order_verdict`,
  `merge_policy`, `ci_plan`, `task_pr_gaps`; CLI `parse|target|rollup|order|ci|task` and
  `--self-test`.
- `scripts/ci/tests/branch_model.sh` — offline red-before/green-after harness, scenarios
  `BM.1`–`BM.8`, wired into `scripts/ci/early-gate.sh` as the path-gated `branch_model` fixture.

**Adopted 2026-12-29 (D4).** ADR 0044 is Accepted; the four owner decisions
(branch names as proposed; no merge queue below `main`; rulesets by an ops step at the A4
boundary; the programme owner signs adoption) are settled.

**Deferred (contested by the in-flight #3832 / #4166 lanes, or ops):**

- `.github/workflows/ci-public.yml` (add the `branch-model` job/check), `preflight.yml` (the
  `wp/**` trigger is #3832's), `merge-flow.yml` + `scripts/ci/merge_flow.py` (base-aware conflict
  check and enqueue only on `main`).
- `.claude/hooks/block-unissued-pr.py`, `block-pr-flags.py`, `block-unready-claim.py`,
  `block-over-cap-lane.py`; the global `block-duplicate-pr.py` and `claim-before-branch.py`.
- `scripts/ci/pr_contract.py`, `scripts/ci/board.py`, `scripts/ci/sequencing.py` wiring of
  `branch_model` (pure functions already available).
- GitHub rulesets for `project/**` and `tranche/**`; live branch creation.
- `docs/plans/03-DELIVERY.md`, `.claude/skills/conveyor-ci-flow/SKILL.md`, `CLAUDE.md` text
  updates (done).

## 9. Migration and compatibility (in-flight work, 2026-12-27)

- **Forward-only.** In-flight `issue/<n>-<slug>` lanes and open PRs keep the current protocol and
  target `main`. They are never re-branched or re-PR'd.
- **Branches and routing.** At 2026-12-27 the model was design + pure resolver; the branch
  hierarchy operations (`ensure_branch_hierarchy.py`, `route_pr_bases.py`) and the
  `project/REMED` branch landed after. The `project/**`/`tranche/**` rulesets remain the ops
  step at the A4 boundary (settled 2026-12-29).
- **Tranche state.** The live design-pack-data snapshot has tranches 0–13 `planned` and 14–17
  `retired` (the A3 re-baseline); the sequencing gate is in force only when exactly one tranche
  is `authorised`/`in_review`. `order_verdict` reports `sequencing.in_force` and applies the
  active-tranche check only when in force (same rule as ADR 0043 / `sequencing.py`).
- **Record authority.** `docs/design/data/msp.json` + `programme.json` and the A3 plan both
  normalise through `work_package_lineage.normalize_record`; `branch_model.py` reads either.

## 10. Open questions — settled 2026-12-29 (owner direction D4)

1. **Branch names — as proposed:** `tranche/<n>-<slug>`, `project/<KEY>`,
   `wp/<project-key>-<wp8>-<slug>`; the tranche number and project key are load-bearing, the slug
   illustrative.
2. **No merge queue below `main`:** strict up-to-date + squash merge below `main`; a merge commit for a sync.
3. **Rulesets:** the `project/**` and `tranche/**` rulesets are created by an ops step at the A4
   boundary, not by automation in a PR.
4. **Adoption signer:** the programme owner signs the ADR 0044 adoption (accepted 2026-12-29).
