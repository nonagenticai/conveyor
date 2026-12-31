# Hierarchical branch/merge CI — tranche branch, project branch, one project PR, task commits

**Status:** accepted design supporting ADR `0044-hierarchical-branch-merge-ci.md` (accepted 2026-12-29) · Date: 2026-12-27 ·
Issue: #4184 · Owner direction: 2026-12-27, amended 2026-12-28 ("project = one PR") and adopted 2026-12-29 (D4).

This document is the design evidence for ADR 0044. It defines the branch topology, the roll-up
ladder and what "completed unit of work" means at each level, the order of execution within a
tranche and a project, the CI plan per level, how "PR as commit" is prevented, how the model
interacts with the existing ADR 0043 rules and the exact changes the workflow and hook files
need. The pure resolver `scripts/ci/branch_model.py` and its harness
`scripts/ci/tests/branch_model.sh` (BM.1–BM.8) implement and prove the machine-checkable parts.

**Adopted model (2026-12-28, owner direction; accepted 2026-12-29): a project is ONE PR.** The
project's one non-draft PR `project/<KEY>` → `tranche/<n>-<slug>` carries its work packages as
commits (or nested `task` issues); a work package never gets its own PR; a
`wp/<project-key>-<wp8>-<slug>` branch may be merged locally into `project/<KEY>` with no PR of
its own. The 2026-12-27 layer in which a `wp/...` branch opened its own PR into `project/<KEY>`
is superseded by commits-into-project; the design and resolver text below is kept with that
layer noted, and re-wiring `branch_model.py` / the hooks is a follow-up.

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
| Repo merge methods | squash + rebase allowed, merge commit disallowed, auto-merge allowed | `repos/nonagenticai/conveyor` settings, 2026-12-27 |

ADR 0043 made a work package one PR and a task a commit, but every work-package PR still targets
`main` and waits in the single main merge queue behind unrelated projects. The owner direction of
2026-12-27 moves the integration points down a level: a tranche is a long-living branch, a project
is a long-living branch under it. The 2026-12-28 owner direction then made the project the one PR
unit: its work packages are commits (or nested `task` issues) inside that PR, never their own PR.

## 2. Branch topology

```
main                                      receives completed tranches only (merge queue)
└── tranche/<n>-<slug>                    long-living; one per tranche (n = tranche number)
    └── project/<KEY>                     long-living; one per project (KEY = project key); ONE PR into its tranche
        └── wp/<project-key>-<wp8>-<slug> work-package branch; merged locally into project/<KEY>, no PR of its own
            └── task commits              commits or nested task issues, never a branch or PR
```

| Branch | Shape (regex) | Cut from / base | PR target | Lifetime |
|---|---|---|---|---|
| `main` | `main` | — | — | permanent |
| tranche | `^tranche/(?P<number>\d+)-(?P<slug>[a-z0-9][a-z0-9-]*)$` | `main` when the tranche is the unique authorised active tranche (or being assembled for its final merge) | `main` (`Rolls-up: tranche <n>`) | the tranche |
| project | `^project/(?P<key>[A-Za-z0-9][A-Za-z0-9._-]*)$` | the tranche branch of the project's tranche in the programme record | its tranche branch — **the project's one PR** (`Rolls-up: project <KEY>`) | the project |
| work package | `^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$` (ADR 0043) | `project/<KEY>` | **none** — merged locally into `project/<KEY>` (fetch, merge, push) with no PR of its own; commits inside the project's one PR | one work package |
| legacy issue | `^issue/(?P<issue>\d+)-(?P<slug>.+)$` | `main` | `main` | grandfathered in-flight |
| task | `^tasks?/` | — | — | **refused** (`task_branch_forbidden`) |

Rules (`scripts/ci/branch_model.py:parse_branch,expected_base,pr_target_gaps,target_verdict`):

- A `project/<KEY>` head must target a `tranche/<n>-...` branch whose number equals the project's
  tranche in the programme record (`project_tranche_mismatch`); without a record only the shape
  is checked. A project has ONE PR; a second PR for the same project is refused
  `duplicate_work_package_pr`.
- A `tranche/<n>-<slug>` head must target `main` (`wrong_base` otherwise).
- A `wp/...` branch is **not a PR head** in the adopted model: it is merged locally into its
  `project/<KEY>` with no PR of its own. The pure resolver and hooks still encode the superseded
  2026-12-27 `wp/...` → `project/<KEY>` PR target (`wrong_base` when targeting `main` or another
  project) until the enforcement follow-up lands.
- A legacy `issue/<n>-<slug>` head targets `main` (unchanged).
- A `task/...` head is refused `task_branch_forbidden`; an unknown shape is refused
  `unknown_branch_shape`.
- `expected_base(head, record)` names the required base for tooling and tests.

Branches are created by the delivery session that owns the roll-up (the project branch when the
project is admitted, the tranche branch when the tranche is admitted); they are never created by
a task. The programme record (`docs/design/data/**`, the A3 plan) is the authority for which
tranche a project belongs to and which tranche is active — not the branch name.

## 3. The roll-up ladder and its acceptance

```
task  --commit on wp/...-->  work package  --commits on project/<KEY> (in the project's one PR)-->  accepted WP
      --all scoped WPs accepted-->  project complete  --the project's one PR into tranche/<n>-...-->  tranche branch
      --all projects + tranche deps complete-->  tranche complete  --roll-up PR into main-->  main
```

| Level | "Completed unit of work" means | Gate that proves it | Evidence |
|---|---|---|---|
| Task | a commit on the work-package branch / project PR branch (or a nested `task` issue closed by the project PR) | local `scripts/ci/gate-affected.sh` at the commit; `preflight.yml` compile loop on the `wp/**` push | commit SHA; no CI verdict of its own |
| Work package | its commits merged into `project/<KEY>` inside the project's one PR (never a PR of its own) | `ci-public` pull_request suite green at the project PR head; per-scenario `@verify` attestation at the acceptance/merge SHA; `work_package_acceptance/v1` recorded | project PR number + merge SHA + per-scenario receipts (ADR 0043) |
| Project | every work package in the project's scope is `accepted`: the accepted scope baseline when present, else all its WBS work packages | `branch_model.py:project_rollup_gaps` is empty (`project_incomplete`, `project_no_work_packages` otherwise); the project's one PR carries `Rolls-up: project <KEY>` | project PR merged into the tranche branch; project board shows `Accepted` |
| Tranche | every project of the tranche is complete and every `depends_on_tranches` prerequisite is complete | `branch_model.py:tranche_rollup_gaps` is empty (`tranche_incomplete`, `tranche_dependency_open`, `tranche_dependency_missing`); tranche exit gate (`scripts/check-tranche-exit.py`); roll-up PR body carries `Rolls-up: tranche <n>` | tranche→main PR merged; main receives the tranche |
| Main | a completed tranche has landed | main ruleset: nine required contexts + merge queue (`merge_group` validation) + push-main validation | merge SHA on `main` |

- **Project PR and roll-up markers.** A project PR (`project/<KEY>` → `tranche/<n>-<slug>`) is
  the delivery PR: it carries `Closes #<anchor>` / `Closes #<task>` for its work packages and
  `Rolls-up: project <KEY>`. A tranche roll-up PR (`tranche/<n>-<slug>` → `main`) carries
  `Rolls-up: tranche <n>` and no unit closing line. `branch_model.py:rollup_marker,rollup_marker_gaps`
  reads and checks the markers (`rollup_marker_missing` when absent or mismatched).
- **Work-package acceptance** keeps ADR 0043's rule: `wbs.update status=accepted` requires the
  typed `work_package_acceptance/v1` record naming the project PR and its merge SHA plus a
  passing receipt for every scenario `@verify` id at that SHA. The roll-up ladder reads
  `accepted` WPs from the record (`wbs_nodes` status) or an explicit override in tests.
- **Scope.** A project's scope for completeness is its accepted scope baseline
  (`project_baselines` kind `scope`, approved, frozen, distinct taker) when present; a work
  package outside the baseline does not block the project roll-up. Without a baseline every WBS
  work package of the project counts; a project with no work package cannot prove completeness
  (`project_no_work_packages`).
- **The single final feedback.** `main` only receives completed tranches (at most 14 merges in
  the A3 plan instead of 294 work-package merges). Integration is proven progressively on the
  project branch (per WP) and the tranche branch (per project); the delay of the final `main`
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
  worked in parallel; their commits land on the project branch inside the project's one PR in
  any order.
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
| Project PR (one PR per project; carries its work packages as commits) | `pull_request` `project/<KEY>` → `tranche/<n>-<slug>` | `ci-public.yml` `pull_request` suite (`classify`, `checks-early`, `checks-fast`, affected `checks-shard`, `checks-doc`, `policy` incl. DCO, `design-pack`, `secret-scan`, `no-private-refs`, `pr-contract`, `scenario-attest`; `web`/`walk` path-gated) + `branch-model` roll-up check (`rollup_verdict`) | nine + `branch-model` | **1 PR run + at most 1 fix run** | squash; **no merge queue**; strict up-to-date; the PR run validates the merged tree |
| Project merge | into `tranche/<n>-<slug>` | none extra | — | 0 | squash on green PR (up to date) |
| Tranche roll-up | `pull_request` `tranche/<n>-<slug>` → `main` | `ci-public.yml` `pull_request` suite + `branch-model` roll-up check + tranche exit gate | nine + `branch-model` | **1 PR run + at most 1 fix run** | main merge queue (HEADGREEN/build-1 target), squash |
| Tranche merge | `merge_group` on `main` | one `merge_group` validation of the queued tree | the nine (queue-effective five) | **1 merge_group run** | queue squash onto `main` |
| Main | `push: main` | existing main validation with proven-push skip | the nine | 1 push run | — |
| `project/**`, `tranche/**` | push | **none** — the branches move only by merged roll-up PRs | — | 0 | — |

**Why this removes waiting and repeated full suites.**

- A project PR (carrying its work packages as commits) competes only with the other projects of
  its own tranche (bounded by the project's `needs` order), not with every project on `main`. The
  main queue only sees one entry per completed tranche. There is no separate per-work-package PR
  run: that 2026-12-27 layer is superseded by commits-into-project (2026-12-28).
- The `pull_request` suite runs on the PR's merge ref (base + head); with a strict up-to-date
  branch and a squash merge the merged tree equals the validated tree, so no `merge_group` run is
  needed below `main`. That is the difference from ADR 0043's "one PR run + one merge_group run
  per WP".
- Task commits pay only the free preflight compile loop; no suite runs per commit.
- **Supersession:** the `pull_request` concurrency group is per PR ref with `cancel-in-progress`
  (live: #3832/`ci-public.yml`); a fix push supersedes the previous PR run. `push`/`merge_group`
  runs are never cancelled (existing rule). `wp/**` is the preflight trigger (#3832 in flight).
- **Budget mapping.** Per project: 1 PR run (+1 fix). Per tranche: 1 PR run (+1 fix) + 1
  `merge_group` + 1 push-main. No push run on `project/**` or `tranche/**`. A red twice stops the
  lane (blocked + handoff), never a CI probe.
- **Required contexts.** The nine context names are unchanged so `ci-public.yml`, `pr_state.py`
  and `merge_proven.py` keep working; the ruleset for `project/**` and `tranche/**` requires the
  same nine plus `branch-model` (a check run emitted by a `branch-model` job that runs
  `branch_model.py target` on every PR and `rollup` on roll-up PRs). The main ruleset is
  unchanged.

## 6. Preventing "PR as commit"

- **A task is a commit on the work-package branch** (or a nested `task` issue closed by the
  project PR). A `task/...` branch head is refused `task_branch_forbidden`; a PR whose body
  closes a `task` issue is refused `task_pr_forbidden` (`branch_model.py:task_pr_gaps`, and
  `work_package_lineage.py:lineage_verdict` for the full contract). A defect or follow-up found
  mid-flight is another commit on the same branch.
- **One PR per project.** A work package never gets its own PR; its commits land inside the
  project's one PR. A second PR for the same project — or naming the same `wp:<uuid>` — is
  refused `duplicate_work_package_pr` (`work_package_lineage.py:multiplicity_gaps`).
- **The project PR is the only PR below the tranche branch.** A tranche roll-up PR is the only
  PR above it; a `wp/...` branch merges locally into `project/<KEY>` with no PR of its own.
- **Session guidance.** `docs/plans/03-DELIVERY.md` § The PR — exactly one, the `issue-deliver`
  and `conveyor-ci-flow` skills, and `CLAUDE.md` state: a PR is a unit of delivery (one project
  PR, a tranche roll-up), never a commit; never open a PR per small change; fix on the same
  branch. The hooks (`block-unissued-pr.py`, `block-pr-flags.py`) enforce the shape at PR
  creation (still reading the superseded `wp/...` PR head until the enforcement follow-up).
- **Measured anti-pattern this prevents:** ADR 0043 measured 40 issues closed by more than one
  merged PR (41 extra PRs), 29 issues reusing an `issue/<n>-*` branch prefix for a second PR, and
  2.6 `ci-public` PR runs per branch; every such PR was a commit wearing a PR.

## 7. Interaction with existing rules and the exact changes needed

| Existing rule | Interaction | Change needed | File |
|---|---|---|---|
| ADR 0043 work-package lineage | **superseded in part**: the delivery unit is the project (one PR per project); work packages are commits or nested `task` issues inside it, never their own PR; task = commit retained | project PR target `project/<KEY>` → `tranche/<n>-<slug>`, `wp/...` merges locally into `project/<KEY>` with no PR; re-wire `branch_model.py`/hooks from the superseded `wp/...` → `project/<KEY>` PR target | `scripts/ci/branch_model.py` (re-wire follow-up); `scripts/ci/pr_contract.py` (deferred) |
| ADR 0043 HEADGREEN/build-1 main queue | retained on `main`; not applied below `main` | none (ruleset 27178695 / #2917) | — |
| `main` branch protection (nine contexts) | retained for tranche→main PRs | none | — |
| `wp/**` preflight trigger | retained | none here (#3832 in flight) | `.github/workflows/preflight.yml` |
| `ci-public.yml` triggers | `pull_request` already fires for any base; `merge_group` only fires where a merge queue exists (`main`) | add a `branch-model` job/step for PRs whose base is `project/**`/`tranche/**` (target + roll-up check) emitting the `branch-model` check run; `classify`/shards unchanged; document the base-aware plan | `.github/workflows/ci-public.yml` |
| `merge-flow.yml` / `scripts/ci/merge_flow.py` | the sweep currently checks conflicts against `main` and enqueues on `main` only | check conflicts against each PR's `baseRefName`; enqueue only for base `main` (lower levels merge directly on green, no queue) | `.github/workflows/merge-flow.yml`, `scripts/ci/merge_flow.py` |
| `block-unissued-pr.py` | requires head `issue/<n>-*` and `Closes #<n>`; currently also accepts the superseded `wp/...` → `project/<KEY>` PR head | accept `project/<KEY>` → `tranche/...` (the project's one PR, four headings + `Closes #<anchor>` + `Rolls-up: project <KEY>`), `tranche/...` → `main` with `Rolls-up: tranche <n>`; refuse `project/`→`main` and `task/...`; re-wire off the superseded `wp/...` PR head | `.claude/hooks/block-unissued-pr.py` |
| `block-pr-flags.py` | denies `gh pr merge --squash` everywhere (main is a queue repo) | allow `--squash` when the PR base is not `main` (project/tranche roll-ups squash); keep denying on `main`; keep `--draft`/`--delete-branch` denied | `.claude/hooks/block-pr-flags.py` |
| `block-unready-claim.py` / `block-over-cap-lane.py` | claim hooks for `issue/` (`wp/` via #4166) | `project/...`/`tranche/...` branch creation is a roll-up action, not a unit claim: admit when the record says the project/tranche is active (or the branch exists); exclude them from the WIP lane count | `.claude/hooks/block-unready-claim.py`, `.claude/hooks/block-over-cap-lane.py` |
| `block-duplicate-pr.py` (global) | one PR per unit | allow roll-up PRs (`project/...`, `tranche/...`) as distinct units; keep the one-PR-per-project rule (a work package never gets its own PR) | `~/.claude/hooks/block-duplicate-pr.py` |
| `claim-before-branch.py` (global) | a new branch needs a pushed claim | admit `project/...`/`tranche/...` creation when the parent branch exists / record admits it | `~/.claude/hooks/claim-before-branch.py` |
| `scripts/ci/board.py --claim-check` | unit/WP claim | add project/tranche order via `branch_model.order_verdict` | `scripts/ci/board.py` |
| `scripts/ci/pr_contract.py` | issue-linked PR contract | project PR path (one PR per project, base-aware, `Rolls-up: project <KEY>` + `Closes #<anchor>`/`Closes #<task>`) and tranche roll-up path (delegate to `branch_model.rollup_verdict`) | `scripts/ci/pr_contract.py` |
| `scripts/ci/sequencing.py` | loads the sequencing record | expose `project_needs`/`tranche_order_gaps` via `branch_model` | `scripts/ci/sequencing.py` |
| `03-DELIVERY.md` § integration branch policy | states the accepted ADR 0044 hierarchy and the 2026-12-28 project = one PR model (replacing "`main` is the single integration branch / long-lived tranche or project branches are not the default") | state the hierarchy, the project = one PR model, the roll-up ladder, the order and the per-level CI budget | `docs/plans/03-DELIVERY.md` (updated 2026-12-29) |
| `conveyor-ci-flow` skill / `CLAUDE.md` | "Integration branch policy" / role line | updated to the hierarchy and project = one PR (2026-12-28) | `.claude/skills/conveyor-ci-flow/SKILL.md`, `CLAUDE.md` |
| rulesets (GitHub, not a file) | new rulesets `project/**` and `tranche/**`: `pull_request` rule, required checks nine + `branch-model`, strict up-to-date, squash only, **no** `merge_queue` rule; restrict updates to the automation | created by an ops step at the A4 boundary (settled 2026-12-29) | GitHub repository rulesets |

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

**Adopted 2026-12-29 (D4).** ADR 0044 is Accepted with the 2026-12-28 "project = one PR" model:
the project's one PR carries its work packages as commits; a work package never gets its own PR;
`wp/...` branches merge locally into `project/<KEY>` with no PR; the four owner decisions
(branch names as proposed; no merge queue below `main`; rulesets by an ops step at the A4
boundary; the programme owner signs adoption) are settled. The pure resolver and hooks still
encode the superseded 2026-12-27 `wp/...` → `project/<KEY>` PR target; re-wiring them to the
project = one PR model is a recorded follow-up (not part of this docs/test-consistency unit).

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
  updates (done; `03-DELIVERY.md` aligned to project = one PR on 2026-12-29).
- Re-wiring `scripts/ci/branch_model.py`, `scripts/ci/work_package_lineage.py`, the hooks and
  `pr_contract.py` from the superseded `wp/...` PR-into-project layer to commits-into-project
  (follow-up).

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
2. **No merge queue below `main`:** strict up-to-date + squash merge below `main`.
3. **Rulesets:** the `project/**` and `tranche/**` rulesets are created by an ops step at the A4
   boundary, not by automation in a PR.
4. **Adoption signer:** the programme owner signs the ADR 0044 adoption (accepted 2026-12-29).
