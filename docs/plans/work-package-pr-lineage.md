# Work-package PR lineage — programme → tranche → project (GitHub Project) → work package (PR) → task (issue/commit)

**Status:** proposed design supporting ADR `0043-work-package-pr-lineage.md` · Date: 2026-12-26 ·
Issue: #3800 · Owner direction: 2026-12-26 (programme remediation).

This document is the design evidence for ADR 0043. It measures the current mechanics, defines the
target mapping, lists the gap between the current gates/contracts and the target, records the
migration/compatibility rule for in-flight work, and names what is implemented in this unit and
what is deferred to the contested R2 sequencing unit (#3788) or to an owner decision.

## 1. Measured evidence (2026-12-26, `origin/main@f25214670a`)

### 1.1 CI runner time and waiting

Source: GitHub REST `repos/nonagenticai/conveyor/actions/workflows/<wf>/runs` (pages of 100) and
`repos/nonagenticai/conveyor/pulls?state=closed`, window 2026-12-22..2026-12-26.

| Workflow | Runs since 2026-12-22 | Events | Run-minutes | Median run |
|---|---:|---|---:|---:|
| `ci-public.yml` | 1,138 | 682 `pull_request`, 288 `merge_group`, 156 `push`, 12 dispatch | 35,557 | 28.5 m |
| `web.yml` | 886 | 592 `pull_request`, 288 `merge_group`, 6 `push` | 6,090 | 0.9 m |
| `walk.yml` | 927 | 593 `pull_request`, 288 `merge_group`, 44 `push`, 2 dispatch | 6,347 | 1.3 m |
| `preflight.yml` | 1,051 | 1,050 `push`, 1 dispatch | 14,079 | 7.5 m |
| **Total** | **4,002** | — | **62,073** | — |

- **62,073 workflow-minutes for 182 merged PRs** in the window (≈ 341 workflow-minutes per
  merged PR; `ci-public` alone 195 minutes per merge).
- **`ci-public` `pull_request` runs per branch:** 262 distinct PR head branches carried 683
  runs (2.6 per branch); **129 of 262 (49.2%) ran more than once**; the distribution starts
  `{1:133, 2:55, 3:26, 4:21, 5:9, 6:3, 7:3, 8:1, 9:2, 10:1, 12:2, 14:1, 15:2, 21:1, 34:1, 35:1}`.
- **Merge queue:** 288 `merge_group` runs validated 182 merges (1.58 per merge) under the live
  ALLGREEN / `max_entries_to_build: 3` queue, where each queued entry chains a cumulative build.
- **Waiting:** PR created → merged median **3.0 h**, p90 **12.2 h**, max **52.1 h**; only 28 of
  182 merged within one hour of opening.
- The written budget is 2 full runs per issue (PR + merge), plus at most one fix run after a red;
  the branch data shows the budget is exceeded in practice.

### 1.2 Multiple PRs per issue and batch heads

Source: `repos/nonagenticai/conveyor/pulls?state=closed` (1,660 merged PRs), bodies parsed for
`Closes #<n>`.

- 1,437 merged PRs carry at least one `Closes #N`; 223 carry none (35 automation registry
  refreshes, 11 dependabot, 2 lane, 1 renovate, etc.).
- **40 issues were closed by more than one merged PR** (39 by two PRs, 1 by three: #1978 with
  PRs 1983, 2009, 3673); 41 extra PRs. 29 issues reused the same `issue/<n>-*` branch prefix for
  a second PR.
- The recurring cause is rework/re-audit PRs on a reopened issue (#2167/PR #2212 then #3705;
  #2441/PR #2640 then #3652) and split deliveries; each PR pays its own full CI run.
- In flight on 2026-12-26: PR **#3780** (head `issue/3330-rework-pin-refresh`, batch 3) closes
  27 issues in one body and absorbs batch-2/batch-1/batch-0 heads; 51 remote `issue/*` branches;
  5 open PRs (#3780, #3796, #3798, #3799, #3720). The batch PR is a de-facto work-package PR in
  the current shape.

### 1.3 Record ↔ GitHub lineage drift

Source: `python3 scripts/ci/programme_hierarchy.py --record docs/design/data` over the
committed `docs/design/data/issues.json` at `f25214670a` (1,910 issues, 1,797 `unit`) and the
`docs/design/data` snapshot.

| Measure | Value |
|---|---:|
| Programme projects / tranches | 82 / 18 |
| WBS `work_package` nodes | 54 (4 accepted, 50 open) |
| Work packages with a linked issue | 9 of 54 (45 with no issue) |
| Unit issues carrying `wp:<uuid>` | 1 of 1,797 (issue #3) |
| Projects with no WBS work package | 70 of 82 |
| Unit issues with a project-key label | 1,253 of 1,797 (544 with none) |
| Registry issues resolving to no project | 637 of 1,910 |
| Projects with tranche membership disagreement | 2 (`BLOG-PROGRAMME`, `CODING-DRILL`; 64 hierarchy gap rows: 2 projects, 62 issues) |
| Open unit issues with a `wp:` label | 0 of 160 open units |

The WBS work package — the node the programme record calls a work package — is not the object
the delivery protocol uses. The 2026-12-01 "delivery work package" rule (one issue absorbing
2–10 former units) lives in `docs/plans/03-DELIVERY.md` § The unit and `issue_contract.py`
(`Package:` guard) and is explicitly *not* a WBS `wp:<uuid>` node. There is no GitHub Project
object: `grep -rn 'projectV2\|GitHub Project'` over `*.py`/`*.rs` returns nothing, and
`docs/plans/delivery-system-rework.md` (2026-11-26) lists Projects V2 as out of scope.

### 1.4 Current mechanics (what exists)

- **Record:** `seed/programme.json` (75 projects), `seed/programme-definition.json` (12 benefits,
  4 jobs, 16 links, 17 tranches), `docs/design/data/programme.json` + `msp.json` (82 projects, 18
  tranches, 177 WBS nodes of which 54 `work_package`, 203 `project_dependencies` edges — 28
  untyped), `scripts/programme-record.py` (governed action writes with read-back).
- **GitHub linkage:** `scripts/ci/programme_hierarchy.py` resolves an issue to project key label
  → `project`, its `## Programme` Tranche and milestone `T<n>` → tranche, and `wp:<uuid>` labels
  → WBS work packages. `scripts/ci/issue_integrity.py` enforces the hierarchy binding on new
  `unit` issues (forward-only from 2026-12-22) and closure evidence on `unit` issues.
- **Delivery protocol:** `docs/plans/03-DELIVERY.md` — one issue = one branch `issue/<n>-<slug>`
  = exactly one PR `Closes #<n>`; slices are commits; hooks `block-unready-claim.py`
  (`issue/<n>-*` branch creation needs `board.py --contract N` ready), `block-unissued-pr.py`
  (head `issue/<n>-<slug>`, a `Closes` line, the four delivery headings), `block-ungated-pr.py`
  (`gate-affected.sh` stamp), `block-over-cap-lane.py` (WIP cap 50), `block-unmerged-close.py`
  (unit closure needs a merged PR).
- **Contracts:** `scripts/ci/issue_contract.py` (issue body: story, Gherkin `@verify`, INVEST,
  per-scenario DoD, `Package:` queue guard, Programme tranche resolution, hierarchy binding) and
  `scripts/ci/pr_contract.py` (PR body compared with the linked issue body: `Closes #N`, story,
  scenarios, INVEST, DoD evidence rows, verify-command consistency, `@verify` binding to changed
  test files). `scripts/ci/board.py` is the readiness/claim instrument; `scenario_attest.py`
  proves every `@verify` id on an executed result at the PR head.
- **WBS status:** `crates/actions/src/spine/mod.rs:wbs_update@1007cd4853` accepts `status` in
  `open | accepted | cancelled`; `accepted` requires only a non-empty `evidence` value
  (`carries_evidence`) with an `If-Match` version precondition; it does not require a merged PR,
  a merge SHA or per-scenario receipts.
- **CI:** `.github/workflows/ci-public.yml` runs on `pull_request`, `merge_group`, `push: main`;
  `preflight.yml` runs on pushes to `issue/**`, `lane/**`, `slice/**`; `.github/workflows/
  issue-integrity.yml` and `board.yml` maintain the issue records; `scripts/ci/pr_state.py` is
  the one bounded wait tool.

## 2. Target model

### 2.1 Level mapping and source of truth

| Level | Conveyor record (canonical programme truth) | GitHub object (canonical execution facts) | Source of truth |
|---|---|---|---|
| Programme | `programme` row + `seed/programme-definition.json` (benefits, jobs, links, tranches) | none — the repository | conveyor record |
| Tranche | `programme_tranche` row: number, state, `authorised_at`, review | Milestone `T<n>` on anchor and task issues (mirror) | conveyor record; milestone mirrors |
| Project | `project` row: key, charter, tranche membership, architecture contract, accepted scope baseline | **GitHub Project (Projects v2)** — one board per project; fields and views below | conveyor record for state/baseline; GitHub Project is an observable derived board, never closure authority |
| Work package | `wbs_node(kind='work_package')`: id, `project_id`, `status` `open→accepted`, `card_id` → `work_package_spec` | **One PR** (one branch, many commits); anchor issue labelled `work-package` + `wp:<uuid>` carries claim, discussion and task nesting, closed by the PR | WBS row = plan identity and acceptance state; PR = delivery diff, CI conclusion and merge SHA |
| Task | task issue (label `task` + `wp:<uuid>`) and commits on the work-package branch | task issue nested under the anchor (native sub-issue) + commit; `Closes #<task>` in the PR body | issue/commit; a task never gets its own branch or PR |

GitHub labels, issue state and PR state are **never** programme status; the record plus the
evidence ledger is the one status authority. The board mirrors the record: a field edit on the
board does not write programme state.

### 2.2 Work-package PR shape

- **Branch:** `wp/<project-key>-<wp8>-<slug>` where `wp8` is the first 8 hex characters of the
  WBS node UUID (e.g. `wp/T0-01a20255-the-16-internal-actions`). Transitional form: a legacy
  `issue/<anchor>-<slug>` branch whose anchor issue carries `wp:<uuid>` on the same project is
  accepted until the anchor migrates.
- **One branch, many commits:** one commit per task/slice/defect; commits are pushed to the
  branch while the PR is not yet open (branch pushes run only the free `preflight.yml`
  compile/lint loop). The PR opens once, non-draft, when the local `gate-affected.sh` gate is
  green and the acceptance is ready. Fixes are commits on the same branch (at most one fix run).
- **PR body:** `Closes #<anchor>` + one `Closes #<task>` per task; `## Programme` table with
  `Project`, `Tranche`, `Work package` (`wp:<uuid>`), `Benefits`, `ADM phase/plateau`; the four
  delivery artefacts: `## User story`, `## Acceptance criteria` Gherkin with a unique
  `@verify=<id>` per scenario, `## Definition of ready` (six INVEST rows with this work package's
  evidence), `## Definition of done` (one row per scenario with command, result, SHA, `Verify:`).
- **One PR per work package:** a second PR naming the same `wp:<uuid>` is refused with
  `duplicate_work_package_pr`; a task issue with its own branch/PR is refused with
  `task_pr_forbidden`.

### 2.3 BDD spec, `@verify` and acceptance receipts

- The spec has one record-side home: the WBS work package's `card_id` → `work_package_spec`
  (story, Gherkin scenarios, INVEST DoR, derived DoD; SPEC_V2 §5.8). For a repo-only work package
  with no card, the work-package PR body is the instance carrying the same four artefacts.
- Every scenario carries a repository-unique `@verify=<id>` tag; the id binds to a tagged test
  changed by the work-package PR (or a cited successful recorded run). `scenario_attest` proves
  each id on an executed result at the PR head; the DoD row carries the command, result and SHA.
- The **acceptance receipt** is typed `work_package_acceptance/v1`:
  `{work_package_id, status: accepted, evidence: {pr_number, merge_sha, scenarios: {<verify_id>:
  {result: pass, sha: merge_sha}}}}`. A scenario receipt is valid only at the result SHA; a
  missing, failed or stale-SHA receipt refuses acceptance. `wbs.update status=accepted` must
  require this record, and a work package may be accepted only once, after its PR is merged.

### 2.4 Sequencing

- R2 (`#3788`) defines the sequencing record: `tranches` (active state `authorised` or
  `in_review`), `projects` (`meta.tranche`), `wbs_nodes`, `project_baselines` (kind `scope`,
  approved by a distinct approver, frozen snapshot listing WBS ids), and typed `needs` edges
  (`wbs_dependencies` kind `needs`, or `meta.needs` / `meta.depends_on` entries of kind `needs`).
- The gate is in force only when **exactly one** tranche is active. A work-package PR is
  admissible only when its work package belongs to a project in that active tranche, is listed in
  that project's accepted scope baseline, and every `needs` prerequisite work package is
  `accepted`. Zero or several active tranches leave the gate not in force (so the queue is not
  frozen before the A4 re-baseline).
- The gate applies at the work-package (PR/branch) level, not per task: a task commit inherits its
  work package's sequence slot. An out-of-sequence claim/PR is refused naming the tranche,
  baseline or prerequisite gap.

### 2.5 CI once per work package

Budget per work package: **one full `ci-public` `pull_request` run + one `merge_group` run + at
most one fix run after a red**.

1. Tasks are commits on the work-package branch before the PR opens; a branch push runs only
   `preflight.yml` (fmt + clippy, no tests, no service images; free compile/lint loop), not
   `ci-public`.
2. The PR opens once, non-draft, after `bash scripts/ci/gate-affected.sh` exits 0 at the head and
   the acceptance table is complete → one `ci-public` PR run.
3. Further commits are fixes (one fix run budget); red twice → blocked + handoff, not CI probes.
4. Merge queue: target ruleset HEADGREEN with `max_entries_to_build: 1` so a group validates once
   (currently ALLGREEN/build-3: 288 `merge_group` runs for 182 merges). Changing the live ruleset
   is an owner/ops decision recorded in ADR 0043; the PR budget rule is unchanged in-flight.
5. No task-level PRs/slices (each such PR is a full PR run) and no push to probe CI.

## 3. GitHub Project board (projection)

One Projects v2 board per conveyor project, named `<project key> — <project name>`, with:

- **Fields:** `Project` (key), `Tranche` (number), `Work package` (WBS uuid / short title),
  `State` (`Ready | In delivery | Accepted | Blocked | Cancelled` from the WBS node and PR state),
  `Delivery PR` (number), `Merge SHA`, `Scenarios` (`evidenced/total`), `Tasks`.
- **Items:** the project's WBS work packages; each work package item carries its delivery PR
  (`state`, `merged`, `merge_sha`), its anchor issue, and its task issues nested under the anchor
  (native sub-issue parent = anchor number). Items of another project are excluded.
- **Projection:** `scripts/ci/work_package_lineage.py:project_board` is the pure function from
  the record + issues + PRs to the desired board JSON. A live sync action (GraphQL Projects v2)
  is deferred; it needs the GitHub App organisation Projects permission or a human PAT (owner
  decision 4). Board writes never write the record.

## 4. Gap list — current gates/contracts vs target model

| # | Area | Current requirement (file) | Target requirement | Change required | Status in this unit |
|---|---|---|---|---|---|
| G1 | Claim | Branch `issue/<n>-<slug>` created from a `unit` issue whose DoR passes; claim = branch push + `status:claimed` + comment (`block-unready-claim.py`, `block-over-cap-lane.py`, `scripts/ci/board.py:readiness_verdict`) | Claim is a work-package anchor (`wp:<uuid>`) or work-package branch `wp/<project-key>-<wp8>-<slug>`; readiness = work-package BDD + sequencing; WIP cap per work package, not per task | Extend `board.py` readiness/claim and the two hooks to resolve the WBS work package and enforce sequencing; keep `issue/<n>-*` for legacy/in-flight only | Implemented in `board.py:readiness_verdict` (#3834): a `work-package` + `wp:<uuid>` anchor is the claimable WP unit, exempt from the unit content contract; `wp/...` branch claims resolve via `wp_branch_claim`; hooks/CI binding deferred |
| G2 | PR contract | `Closes #N` links one unit issue; PR body compared to that issue body (`scripts/ci/pr_contract.py:contract_gaps`), `unit_dor_unmet`, `unit_scenario_rewritten` | Work-package PR body carries the four artefacts and `## Programme` (`Project`, `Tranche`, `Work package`); `Closes` list anchor + tasks; no issue body needed for a new work-package PR | Add work-package branch to `pr_contract.py` (`work_package_lineage.lineage_verdict`); keep issue-linked check for legacy | Implemented in `pr_contract.py` (#3834): a PR closing an anchor is validated on its own body's four artefacts (`work_package_pr_gaps`), never the anchor issue body; `lineage_pr_gaps` refuses task/duplicate WP PRs; hooks/CI trigger deferred |
| G3 | Branch naming | `block-unissued-pr.py` requires head `^issue/[0-9]+-.+`; `preflight.yml` triggers on `issue/**`, `lane/**`, `slice/**`; `claim-before-branch.py` matches unit id | Accept `wp/<project-key>-<wp8>-<slug>`; add `wp/**` to the preflight trigger; one PR per `wp:<uuid>` | `block-unissued-pr.py` + `preflight.yml` trigger + duplicate-PR overlap review | Deferred — hooks/CI workflow; ADR open decision 3 |
| G4 | WBS status / acceptance | `wbs.update` admits `open|accepted|cancelled`; `accepted` needs only non-empty `evidence`; no PR/merge-SHA/scenario binding (`crates/actions/src/spine/mod.rs:1878`) | `accepted` requires typed `work_package_acceptance/v1`: merged work-package PR, merge SHA, passing receipt per scenario at that SHA; one transition; no open PR | Rust action + store check + migration/contract test; `work_package_lineage.acceptance_gaps` is the pure rule | Pure rule implemented; Rust action deferred (out of this unit's scope) |
| G5 | WBS `needs` edges | `project_dependencies` (203, 28 untyped); no WBS-level `needs` on main; R2 adds `wbs_dependencies`/`meta.needs` semantics | Every work package carries typed `needs` edges; topological order = tranche order (A3) | A3 re-baseline fills WP edges; R2 sequencing functions + `work_package_lineage` resolve them | Pure resolver implements the same `needs` semantics; record data is A3 |
| G6 | Closure | `block-unmerged-close.py` + `issue_integrity.py` protect `unit` issue closure with a merged PR; task/anchor objects do not exist | Anchor closes via the work-package PR; tasks close via `Closes #<task>` in the same PR; a task may not own a branch/PR; project closure still on the closure-review gate | Extend `block-unmerged-close.py`/`issue_integrity.py` to `work-package` and `task` labels; forbid task PRs | Deferred — contested scripts; pure rule in `lineage_verdict` (`task_pr_forbidden`, `anchor_not_closed`) |
| G7 | Issue content contract | Every new `unit` issue carries story/Gherkin/INVEST/DoD; `Package:` guard; hierarchy binding project key + tranche + `wp:` + milestone (`issue_contract.py`) | Anchor issue carries the work-package hierarchy binding; task issues are light (`task` + `wp:<uuid>` + title/scope) and are not delivery units; the four artefacts live on the work-package PR | Make `issue_contract.py` skip the full DoR for `task` issues; require `wp:<uuid>` on anchor; keep binding for new units | Implemented in `issue_contract.py` (#3834): `contract_gaps` exempts a `work-package` anchor from the unit content contract and a `task` is a light nested issue; anchors/tasks are new structure whatever their creation date; hooks/CI binding deferred |
| G8 | GitHub Project | None; `delivery-system-rework.md` declared Projects V2 out of scope (2026-11-26) | One GitHub Project per conveyor project, fields/items in §3 | Projection function + live sync action + GitHub App Projects permission; supersede the out-of-scope line | Pure projection implemented; live sync deferred (owner decision 4) |
| G9 | CI budget | 2 full runs per issue (+1 fix); preflight on push to `issue/**`/`lane/**`/`slice/**`; ALLGREEN/build-3 queue (288 `merge_group` runs / 182 merges) | 1 PR run + 1 merge run (+1 fix) per work package; `wp/**` pushes run preflight only; HEADGREEN/build-1 target | Trigger update, budget text in `03-DELIVERY.md`, queue ruleset change; forward-only for new work packages | Design + evidence recorded; changes deferred (workflow/ruleset/owner decision 5) |
| G10 | Conformance / drift | R2/U3.2 rules operate on unit issues and claim gate (`governance/conformance.json`, `audit-programme-conformance.py`) | Rules also cover duplicate work-package PR, task PR, acceptance without merged PR, WP sequencing; one status source | Add rule entries once R2/U3.2 land | Deferred — contested governance files |
| G11 | Design record | No lineage ADR; `docs/plans/delivery-system-rework.md` says issue=claim, PR=code+CI evidence, Projects V2 out of scope | ADR 0043 + this design doc | New ADR 0043 and this document | **Implemented in this unit** |
| G12 | Implementation & harness | No pure work-package lineage module or harness | `scripts/ci/work_package_lineage.py` + `scripts/ci/tests/work_package_lineage.sh` (WPPR.1–WPPR.8), offline, red-before/green-after | New files | **Implemented in this unit** |

## 5. Migration and compatibility note (in-flight work, 2026-12-26)

The rule is **forward-only**: work that exists before the adoption date merges under the protocol
it was claimed under; it is never reopened or re-branched for the new model.

- **Effective date:** enforcement of the work-package identity on new work starts
  2026-12-27T00:00:00Z (`work_package_lineage.EFFECTIVE_SINCE` / `EFFECTIVE_SINCE_TS`). A PR created before that date (or flagged legacy by
  its caller) is reported `status: legacy` with no target-model gaps. The adoption decision (A4 /
  owner) sets the date at merge; the resolver takes the date as a parameter.
- **In-flight PRs:** #3780 (batch 3, closes 27 issues from `issue/3330-rework-pin-refresh`),
  #3798 (R2 sequencing), #3799 (A2 follow-up), #3720 (research capability), #3796 (registry
  refresh) keep the current protocol. #3798 and #3799 are single-unit PRs; let them land — the
  required changes in §4 compose with R2's gates rather than replacing them.
- **Batch heads (`batch0-registry` 930bf49820, `batch1-bevy-walk` 37ae6b8337, `batch2-misc`
  3b76622bfb and the PR #3780 head):** each is a de-facto work package PR — one branch, many
  commits, many `Closes #N` lines. Do not split it into per-issue PRs. When it merges, record
  its closure set against the WBS work packages it delivers (A3 maps many legacy issues to one
  work package); no `wp:` label is fabricated for legacy issues.
- **Current lanes:** 51 remote `issue/*` branches and their worktrees are grandfathered. A new
  branch for an already-open legacy unit continues `issue/<n>-<slug>`. No force-push, no rebase
  under an in-flight batch.
- **Legacy record gaps are not backfilled automatically:** 45 work packages without an issue,
  70 projects with no work package, 544 unit issues with no project label, 2 projects
  (62 issues) with a membership disagreement. A3's WBS skeleton assigns work packages; legacy issues without `wp:` labels stay
  informational (the 2026-12-22 hierarchy binding is already forward-only). Never invent a node
  id.
- **Labels and milestones:** keep the project-key label, `T<n>` tranche label and `T<n>`
  milestone. New objects add `work-package` (anchor) and `task` labels and carry `wp:<uuid>`;
  the `unit` label stays for legacy delivery units. The `T<n>` label serves both tranche and
  project key when they coincide (e.g. `T0`).
- **Tranche state:** only tranches 15 and 17 are `authorised` in the 2026-12-25 snapshot; the
  sequencing gate stays not in force until A4 sets exactly one active tranche (same rule as R2
  SEQ.8). Phase R remediation units in closed legacy tranche 0 remain exempt.
- **CI/queue:** no live queue or ruleset change is made by this unit. The HEADGREEN/build-1
  change is applied once by ops at the A4 boundary; PRs already opened keep the current budget.
- **Existing `work-package` wording:** the 2026-12-01 "delivery work package" (one issue closing
  2–10 absorbed units) is the same idea in issue form; it is preserved for in-flight work and
  superseded for new work by the work-package PR. No existing issue is rewritten.

## 6. Implemented vs deferred

**Implemented (#3800 — safe, uncontested files):**

- `docs/decisions/0043-work-package-pr-lineage.md` — decision record (accepted 2026-12-26 by #3834).
- `docs/plans/work-package-pr-lineage.md` — this design, evidence, gap list and migration note.
- `scripts/ci/work_package_lineage.py` — pure resolver and contract:
  `parse_branch`, `normalize_record`, `resolve_work_package`, `bdd_gaps`, `sequencing_gaps`,
  `lineage_verdict` (duplicate/task PR, anchor/task closure, receipts, legacy grandfather),
  `acceptance_gaps`, `project_board`; CLI `--record/--pr/--issues/--prs/--receipts/--acceptance/
  --board/--json`.
- `scripts/ci/tests/work_package_lineage.sh` — offline red-before/green-after harness, scenarios
  `WPPR.1`–`WPPR.8` (plus gate-level `WPL.1`–`WPL.9` added by #3834), prints `ok: <id>` and
  exits 0; unknown scenario exits 2.

**Implemented enforcement wiring (#3834, after R2 #3788 merged):**

- `scripts/ci/issue_contract.py` — `lineage_gaps` / contract gate: from 2026-12-27 a new issue
  must be a work-package anchor (`wp:<uuid>` identity) or a `task` nested under one; a task may
  not be claimed as its own branch/PR (`claim=True`); forward-only `LINEAGE_SINCE` grandfather;
  sequencing checks unchanged. A work-package anchor (`work-package` + `wp:<uuid>`) is the
  claimable WP unit and is exempt from the unit-issue four-artefact contract (the anchor is not a
  `unit` issue; the artefacts live on the work-package PR, G2); anchors and tasks are the new
  structure whatever their creation date (the 289 anchors were created 2026-12-26) and are never
  legacy units; the WBS-node check follows the sequencing gate's in-force rule (zero or several
  active tranches leave the gate off).
- `scripts/ci/pr_contract.py` — `lineage_pr_gaps`: refuses `task_pr_forbidden` and
  `duplicate_work_package_pr` (via `work_package_lineage.multiplicity_gaps`) with the PR
  instant `2026-12-27T00:00:00Z` grandfather; accepts a PR whose WP is in the active tranche's
  accepted scope baseline. A PR closing a work-package anchor is validated against its own
  PR body's four artefacts (`work_package_pr_gaps`: story, Gherkin `@verify` scenarios, INVEST
  DoR, per-scenario DoD with evidence and changed-test binding), never against the anchor issue
  body.
- `scripts/ci/board.py` + `scripts/ci/sequencing.py` — work-package identity fed consistently
  from anchor issue `wp:<uuid>` labels and the `wp/<project-key>-<wp8>-<slug>` branch slug; a
  `wp/...` branch claim resolves to its WBS node and is checked against the sequencing gate.
- `scripts/audit-programme-conformance.py`, `governance/conformance.json`,
  `governance/standards-coverage.json` — drift detectors `duplicate_work_package_pr` (P1),
  `task_pr_forbidden` (P1) and `work_package_pr_missing` (P2), each with a coverage entry and
  red/green self-test fixtures; zero new gaps on the committed snapshot.
- `scripts/ci/early-gate.sh` + `scripts/ci/tests/work_package_lineage.sh` — the lineage harness
  is wired into the early gate (path-gated) and adds the gate-level `WPL.1`–`WPL.9` fixtures.
  The sibling Projects v2 board harness `scripts/ci/tests/project_board.sh` (PR #3836) is
  wired in the same registry as a guarded fixture (`job_fixture_optional`: SKIPPED naming the
  absent script until #3836 merges, run by the normal contract once present).
  `.github/workflows/ci-public.yml` checks-fast needs the two steps
  (`run: bash scripts/ci/tests/work_package_lineage.sh` and, once #3836 lands,
  `run: bash scripts/ci/tests/project_board.sh`); workflows are owned by another lane
  (CI budget #3832), so that edit is described rather than made here.

**Deferred (contested or out of scope; required changes named in §4):**

- `.claude/hooks/block-unready-claim.py`, `block-unissued-pr.py`, `block-over-cap-lane.py`,
  `block-unmerged-close.py`, `scripts/ci/issue_integrity.py` — branch/label/closure rules for
  `wp/**`, `work-package`, `task`.
- `.github/workflows/preflight.yml` — add `wp/**` to the push trigger; `.github/workflows/ci-public.yml`
  checks-fast — add the `work_package_lineage.sh` step (owned by the CI budget unit).
- `.github/workflows/ci-public.yml` / `preflight.yml` CI budget and `wp/**` triggers — sibling
  unit #3832.
- `crates/actions/src/spine/mod.rs:wbs_update` + store — typed acceptance evidence for
  `status=accepted`; `wbs_dependencies` typed `needs` edges.
- Live GitHub Project creation and sync — sibling unit #3830 (write route documented in ADR 0043
  adoption decision 4); work-package label backfill — sibling unit #3833.
- Merge-queue ruleset change (ALLGREEN/build-3 to HEADGREEN/build-1) — sibling CI budget unit.
- `docs/plans/03-DELIVERY.md` contract text update (after owner adoption of ADR 0043).

## 7. Open owner decisions

See ADR 0043 § Open owner decisions (board topology, anchor issue, branch convention, Projects v2
write route, merge-queue ruleset change and adoption signer).
