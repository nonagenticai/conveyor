# 0043 — Delivery lineage: a project is a GitHub Project, a work package is a PR, a task is an issue or commit

**Status:** Superseded · Date: 2026-12-26 · Issue: #3800 · Adoption: #3834 (2026-12-26)
Superseded by ADR 0044 (2026-12-29): the delivery unit is the project (one PR per project); its work packages are commits or nested `task` issues inside the project's one PR. ADR 0043's per-work-package PR rule and its per-work-package lineage rules are superseded where they conflict with the 2026-12-28 "project = one PR" owner direction; the record below is kept as history.
- **Adoption:** owner direction 2026-12-26 (programme remediation), adopted 2026-12-26 by #3834:
  all five open decisions resolved using the recommended options (§ Adoption record below).
- **Superseded by:** ADR 0044 `docs/decisions/0044-hierarchical-branch-merge-ci.md` (accepted
  2026-12-29) and the 2026-12-28 owner direction: a project is ONE PR
  (`project/<KEY>` → `tranche/<n>-<slug>`, `Rolls-up: project <KEY>`); its work packages are
  commits (or nested `task` issues) inside that PR and never get their own PR; a
  `wp/<project-key>-<wp8>-<slug>` branch may be merged locally into `project/<KEY>` with no PR of
  its own. The work-package identity below (anchor issue `work-package` + `wp:<uuid>`, task =
  issue or commit, BDD artefacts, `work_package_acceptance/v1`) remains; only the per-work-package
  PR and per-work-package lineage rules conflict and are superseded.
- **Scope:** the delivery lineage model in `docs/plans/work-package-pr-lineage.md`, the pure
  resolver `scripts/ci/work_package_lineage.py` and its offline harness
  `scripts/ci/tests/work_package_lineage.sh`.
- **Owner direction (2026-12-26, programme remediation):** the programme → tranche → project →
  work-package → task lineage is not maintained consistently and GitHub issues are implemented
  using multiple PRs rather than commits. A **work-package should be a PR** (one branch, many
  commits, CI once at PR/merge), a **project should be a GitHub Project** so work is observable,
  with tasks/issues nested underneath, so work is observable and CI runner time is used properly.

## Context (measured 2026-12-26 at `origin/main@f25214670a`)

- **CI runner time (2026-12-22..26):** `ci-public` ran 1,138 times (682 `pull_request`, 288
  `merge_group`, 156 `push`, 12 dispatch) for **35,557 run-minutes**; `web` 886 runs / 6,090
  minutes; `walk` 927 runs / 6,347 minutes; `preflight` 1,051 runs / 14,079 minutes. Total
  **62,073 workflow-minutes for 182 merged PRs** (≈ 341 workflow-minutes per merge).
- **CI repeats per branch:** 262 distinct PR head branches carried 683 `ci-public` `pull_request`
  runs (2.6 runs per branch); **129 of 262 (49.2%) ran more than once**, the worst branch 34–35
  times. 288 `merge_group` runs validated 182 merges under the ALLGREEN/build-3 cumulative queue.
- **Waiting:** PR created → merged median **3.0 h**, p90 **12.2 h**, max 52.1 h; only 28 of 182
  merged within one hour. The budget rule is two full runs per issue (PR + merge) plus one fix
  run, yet the measured mean is ~2.6 PR runs per branch.
- **Multiple PRs per issue:** of 1,660 merged PRs (1,437 carrying `Closes #N`), **40 issues were
  closed by more than one PR** (39 by two, one by three; 41 extra PRs), and 29 issues reused the
  same `issue/<n>-*` branch prefix for a second PR. The live batch head (PR **#3780**, batch 3)
  closes **27 issues** from one branch — a de-facto work-package PR in the current shape.
- **Lineage record drift** (`docs/design/data/issues.json` at `f25214670a` + the
  `docs/design/data` snapshot): **82 projects**, 18 tranches and **54 WBS `work_package` nodes**
  (4 accepted); only **9 work packages have a linked issue**, only **1 unit issue carries a
  `wp:<uuid>` label** (issue #3), **45 work packages have no issue** and **70 projects have no
  work package**. Of **1,797 unit issues**, **544 carry no project label**; **637 of 1,910
  registry issues** resolve to no project; **2 projects** (`BLOG-PROGRAMME`, `CODING-DRILL`)
  carry a tranche membership disagreement (64 hierarchy gap rows: 2 projects, 62 issues).
- **No observable project board:** no GitHub Projects v2 integration exists;
  `docs/plans/delivery-system-rework.md` (2026-11-26) declared Projects V2 out of scope. In flight
  on 2026-12-26: 51 remote `issue/*` branches, 5 open PRs (#3780, #3796, #3798, #3799, #3720).

## Decision

Adopt a five-level delivery lineage whose execution surface is GitHub and whose programme truth
stays in the conveyor record and the evidence ledger:

| Level | Conveyor record (authority for programme state) | GitHub object (authority for execution facts) | Source of truth |
|---|---|---|---|
| Programme | `programme` row + `seed/programme-definition.json` (benefits, links, jobs, tranches) | none — the repository itself | conveyor record |
| Tranche | `programme_tranche` row (number, state, `authorised_at`, review) | Milestone `T<n>` on the work-package anchor and task issues (mirror only) | conveyor record; milestone mirrors |
| Project | `project` row (key, charter, tranche membership, architecture contract, scope baseline) | **GitHub Project (Projects v2)** — one board per project, observable | conveyor record for state/baseline; GitHub Project is a derived board, never closure authority |
| Work package | `wbs_node(kind='work_package')` row (id, `project_id`, status `open→accepted`, `card_id` → `work_package_spec`) | **One PR** on one branch, many commits; an anchor issue (label `work-package`, `wp:<uuid>`) carries claim/discussion/task nesting and is closed by the PR | WBS row = plan identity; PR = delivery, CI conclusion and merge SHA; DoD acceptance moves the WBS row to `accepted` |
| Task | `task` issues (label `task`, `wp:<uuid>`) and commits on the work-package branch | task issue nested under the anchor (native sub-issue) and commit; `Closes #<task>` in the PR body | issue/commit; never its own branch or PR |

1. **A work package is one PR.** One branch `wp/<project-key>-<wp8>-<slug>` (or, in transition, a
   legacy `issue/<anchor>-<slug>` resolved through the anchor's `wp:<uuid>` label), many commits —
   one per task/slice — and one non-draft PR. Task issues are nested under the anchor issue and
   close via `Closes #<task>` lines in the PR body; they never get a branch or a PR of their own.
   A second PR naming the same work package is refused `duplicate_work_package_pr`; a task-owned
   PR is refused `task_pr_forbidden`.
2. **A project is a GitHub Project.** One Projects v2 board per conveyor `project`, carrying
   fields `Project`, `Tranche`, `Work package`, `State` (`Ready | In delivery | Accepted |
   Blocked | Cancelled`), `Delivery PR`, `Merge SHA`, `Scenarios` (`evidenced/total`) and `Tasks`; items are
   that project's work-package PRs, anchor issues and task issues only. The board is projected
   from the record + GitHub facts (`work_package_lineage.project_board`); field edits on the board
   never write programme state.
3. **BDD artefacts and receipts attach to the work-package PR.** The PR body carries the single
   spec instance — `## User story`, `## Acceptance criteria` Gherkin with one unique
   `@verify=<id>` per scenario, `## Definition of ready` (six INVEST rows with evidence) and
   `## Definition of done` (one evidence row per scenario with `Verify:`). `@verify` ids bind to
   tagged tests changed by the PR; `scenario_attest` proves each at the PR head; the merge receipt
   binds to the merge SHA. The WBS `work_package_spec` (via `card_id`) remains the record-side
   home for the same four artefacts; the PR body is the delivery instance checked against it.
4. **Sequencing applies to the work-package PR.** A work-package PR is admitted only when its
   project is in the unique authorised active tranche (`authorised`/`in_review`) and listed in
   that project's accepted frozen scope baseline, and every `needs` prerequisite work package is
   `accepted`. Zero or several active tranches leave the gate not in force until the A4
   re-baseline sets one active tranche (consistent with the R2 sequencing unit, #3788).
5. **Acceptance requires the merge receipt.** `wbs.update status=accepted` is admitted only with
   a typed `work_package_acceptance/v1` evidence record naming the merged work-package PR and its
   merge SHA, plus a passing receipt for every scenario `@verify` id at that merge SHA.
6. **CI runs once per work package.** The budget is **one full `ci-public` PR run, one
   `merge_group` run, and at most one fix run after a red**. Tasks are commits pushed to the
   work-package branch before the PR opens (branch pushes run only the free `preflight.yml`
   compile/lint loop); the PR opens once when the local `gate-affected.sh` gate is green; the
   merge queue validates the group once (HEADGREEN / `max_entries_to_build: 1` is the target
   ruleset change). No push to probe CI and no task-level PR.

## Adoption record (2026-12-26)

The owner direction of 2026-12-26 adopts this decision. The five open decisions are resolved as
follows (the recommended options, as directed):

1. **GitHub Project topology — one Projects v2 board per conveyor project.** Named
   `<project key> — <project name>`, carrying the § Decision 2 fields and items only.
2. **Anchor issue — required.** A work package carries a `work-package` anchor issue with a
   `wp:<uuid>` label for claim, discussion and task nesting; the PR closes the anchor. A `task`
   issue is nested under the anchor and never owns a branch or PR.
3. **Branch convention — `wp/<project-key>-<wp8>-<slug>`**, with the existing
   `issue/<anchor>-<slug>` accepted for the anchor in transition (resolved through the anchor's
   `wp:<uuid>` label).
4. **GitHub Projects v2 write route — whatever the organisation permits, documented.** The
   automated route is a GitHub App with organisation Projects (v2) read/write permission
   (`organization_projects: write`); until the App carries that permission, the board is
   human-maintained through a maintainer PAT while the pure projection
   (`work_package_lineage.project_board`) and the CLI are the source of truth. Live sync is
   deferred to the Projects v2 board unit; no board edit writes programme state.
5. **Merge-queue ruleset change — handled by a sibling unit.** The ALLGREEN/build-3 to
   HEADGREEN/build-1 change (with the CI budget in § Decision 6) is owned by the work-package PR
   CI budget unit, not by this adoption; this ADR records the target and makes no live ruleset
   change.

## Alternatives considered

1. **Keep one issue = one PR and batch via `Closes #N` lines (status quo).** Rejected: the batch
   PR #3780 closes 27 issues from a branch named for one of them, which makes the unit of
   delivery unobservable and still re-runs full CI on every branch push. The measurement is 49.2%
   of PR branches running `ci-public` more than once.
2. **One GitHub Projects v2 board for the whole programme with a Project field.** Viable
   alternative; one board per project gives each project owner an observable board and isolates
   item fields, at the cost of many boards. Recorded as open owner decision 1.
3. **PR-only work packages (no anchor issue).** Simpler GitHub surface, but loses native
   sub-issue nesting, the claim/comment object and the `Closes` anchor; recorded as open owner
   decision 2.
4. **Keep `issue/<n>-<slug>` branch names for work packages.** Avoids editing hook/preflight
   branch patterns now, but conflates task and work-package identity and collides with existing
   issue branches; recorded as open owner decision 3.

## Evidence

- Measured commands: GitHub REST workflow-runs and pulls queries over 2026-12-22..26, recorded in
  `docs/plans/work-package-pr-lineage.md` §1 (ci-public 1,138 runs / 35,557 min; web 886 / 6,090;
  walk 927 / 6,347; preflight 1,051 / 14,079; 182 merged PRs; 262 PR branches, 683 PR runs, 129
  branches >1 run; PR→merge median 3.0 h, p90 12.2 h; 40 issues closed by >1 PR).
- Record measurements: `python3 scripts/ci/programme_hierarchy.py --record docs/design/data`
  (82 projects, 18 tranches, 54 work packages, 4 accepted, 9 with an issue, 45 without,
  544 unit issues with no project label; 637 of 1,910 issues resolve to no project; 2 projects
  with a membership disagreement / 64 hierarchy gap rows).
- Contract and action evidence: `scripts/ci/issue_contract.py:contract_gaps@5d24b6d218`,
  `scripts/ci/pr_contract.py:contract_gaps@019c69ed45`,
  `scripts/ci/board.py:readiness_verdict@2591e5ed09`,
  `crates/actions/src/spine/mod.rs:wbs_update@1007cd4853`,
  `.claude/hooks/block-unready-claim.py@f647cc21d9`, `.claude/hooks/block-unissued-pr.py@76522f3c7f`.

## Consequences

- The line of work becomes observable end to end: programme → tranche → project board → work
  package PR → task issue/commit, with the programme record and the evidence ledger still the
  only status authority (labels, issue state and PR state are never status).
- CI spend concentrates on ready work packages: one PR run and one merge run per work package;
  task commits before PR open pay only the free preflight compile loop.
- The pure resolver `scripts/ci/work_package_lineage.py` implements the target rules offline and
  its harness `scripts/ci/tests/work_package_lineage.sh` proves them red-before/green-after.
- Gate/contract changes to the existing delivery scripts and hooks are recorded in
  `docs/plans/work-package-pr-lineage.md` §4 and deferred where the files are contested by the
  in-flight R2 sequencing unit #3788.
- In-flight work is grandfathered forward-only (see § Migration and compatibility in the design
  doc): legacy PRs, batch heads and open lanes merge under the current protocol; new work carries
  the work-package identity from 2026-12-27T00:00:00Z.
- This supersedes the 2026-11-26 "Projects V2 (a second board) out of scope" line in
  `docs/plans/delivery-system-rework.md` for the project-board level, by owner direction.

## Gap list (summary; full table in the design doc §4)

Current gates/contracts (claims on `issue/<n>-*`, PR contract tied to one issue body, WBS
`wbs.update` accepting any non-empty evidence, no GitHub Project, 2-run-per-issue CI budget,
ALLGREEN/build-3 queue) do not express the target model. Required changes: claim on the
work-package anchor/`wp:<uuid>` with sequencing; PR contract on the work-package PR body;
`wp/**` branch acceptance in hooks and preflight triggers; `wbs.update` typed acceptance
evidence; GitHub Project projection + sync; merge-queue HEADGREEN/build-1; conformance drift
rules for the new objects. The contested files (`scripts/ci/issue_contract.py`,
`scripts/ci/pr_contract.py`, `scripts/ci/board.py`, `scripts/ci/sequencing.py`,
`scripts/audit-programme-conformance.py`, `governance/*`, `.github/workflows/ci-public.yml`,
`scripts/ci/early-gate.sh`) are recorded as required changes, not edited in this unit.

## Open owner decisions — resolved 2026-12-26

All five decisions are resolved by the adoption record above (owner direction 2026-12-26):

1. GitHub Project topology: **resolved** — one Projects v2 board per conveyor project.
2. Anchor issue: **resolved** — a work-package anchor issue is required (`work-package` +
   `wp:<uuid>`); tasks are nested under it.
3. Branch convention: **resolved** — `wp/<project-key>-<wp8>-<slug>`, with the existing
   `issue/<anchor>-<slug>` accepted for the anchor in transition.
4. GitHub Projects v2 write route: **resolved** — whatever the organisation permits (the GitHub
   App organisation Projects permission when granted, otherwise a human-maintained board with a
   PAT); the route is documented and live sync is deferred.
5. Merge-queue ruleset change (ALLGREEN/build-3 to HEADGREEN/build-1) and ADR adoption signer:
   **resolved** — the queue CI change is handled by the sibling work-package PR CI budget unit;
   the ADR is accepted by this adoption record on the 2026-12-26 owner direction.
