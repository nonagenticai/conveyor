# Restructure verification — 2026-12-27 (owner goals a–e)

**Verifier:** fresh independent verifier session (read-only on the shared root; this report is in
its own worktree branch `verify/restructure-verification-2026-12-27`).
**Measured at:** 2026-12-27T07:20–07:45Z.
**Baseline:** `origin/main@611ddc6982951c4e6f7917aa2a57dafca13a5233` (2026-12-27 06:14:43Z).
**Live inputs:** GitHub REST/GraphQL (`gh api`, `gh pr view`, `gh issue view`, `gh run view`,
`gh api graphql` project #2, ruleset 27178695); the deployed record via read-only
`conveyor admin action invoke` (`programmes.list`, `tranches.list`, `projects.get`, `wbs.list`,
`baselines.list`, `architecture.contracts_list`, `documents.list`, `documents.get`,
`actions.list`) and the served design snapshot (`/design/data/msp.json`).

## Verdict

| Goal | Verdict | One line |
|---|---|---|
| (a) programme → tranche → project → work-package → task lineage maintained consistently | **PARTIAL** | A3 plan, the pure resolver and the A4 dossier are on main; the gate wiring (PR #3847) and the record-side actions (PR #3841) are open; the live record is only partially re-baselined; seed not aligned (#4148); the 27 decisions exist only in two open PRs (#4162, #4163) |
| (b) a work package is one PR (one branch, many commits); no multiple PRs per issue | **PARTIAL** | rules implemented and tested offline on main (`work_package_lineage.py`, grandfather `2026-12-27`); no enforcement on main (PR #3847 open), repo hooks still `issue/<n>-slug` only (no PR changes them), and the old habit is still visible (two open PRs #4162/#4163 for the same 27-decision recording; PR #3824 closes 9 issues already closed by #3780) |
| (c) a project is a GitHub Project (observable) | **PARTIAL** | board org #2 `conveyor programme` is live (297 items, 289 anchors) but was created by a manual owner run; the workflow cannot update it (token path PR #4159 open; App token refused `viewerCanCreateProjects=false`; `PROJECT_BOARD_TOKEN` absent; 0 schedule runs); default mode `programme` contradicts the recorded owner decision ADR-0043-1 (one board per project) |
| (d) CI runner time used properly (one PR run + one merge_group + at most one fix run per work-package PR; superseded runs cancelled) | **PARTIAL** | per-PR supersession for `pull_request` already on main (`ci-public.yml`, `web.yml` concurrency); the CI-budget PR #3837 is open (blocked); the live merge-queue ruleset is still ALLGREEN / `max_entries_to_build: 3` — owner decision ADR-0043-5 (HEADGREEN/build-1) not applied |
| (e) in-flight work mapped; all GitHub issues reworked; in-flight sessions aligned | **PARTIAL** | batch PR #4151 is open (blocked); 289 anchors are live and the migration notice is posted (33 targets); task links are partial (12 native sub-issue links, 0 `task` labels, 0 task issues); the issue-rework run applied 0 changes (116 unmatched + 1 ambiguous left); the 7 open PRs are not retermed; `CLAUDE.md`/skills on main still carry the old issue-branch contract |

Nothing is DONE against the owner's five goals on the current main + live state. Everything that is
"live" was done by hand/agent runs (anchors, notice, board, acceptance decision); every enabling
change is an open PR.

## PR / merge state (measured 2026-12-27 07:20–07:35Z)

| PR | Issue | State | Merge state | What it carries |
|---:|---|---|---|---|
| #3847 | #3834 | OPEN | CLEAN, mergeable, 45 checks green, 0 failed | ADR 0043 → **Accepted** + the five adoption decisions; claim gate (`issue_contract.py`, `board.py` `wp_branch_claim`), PR contract (`pr_contract.py`: `duplicate_work_package_pr`, `task_pr_forbidden`, `LINEAGE_SINCE = 2026-12-27`), conformance detectors (`audit-programme-conformance.py`: `duplicate_work_package_pr`, `task_pr_forbidden`, `work_package_pr_missing`), `sequencing.py`, `governance/*.json`, early-gate wiring of `work_package_lineage.sh` |
| #3841 | #3835 | OPEN | CLEAN, mergeable, 47 checks green | record-side actions: `wbs` needs edges, typed `work_package_acceptance/v1`, `programme_definition` jobs (crates + store + migrations) |
| #3837 | #3832 | OPEN | BLOCKED (7 ok, 1 pending) | CI budget: `wp/**` preflight trigger, ci-public body-edit duplicate-run skip, web.yml superseded-head guard, `workflow_gates.json`, `03-DELIVERY.md` |
| #4159 | #4155 | OPEN | BLOCKED (6 ok, 6 pending) | project-board workflow mints the ci-bot App token (`permission-organization-projects: write`), `PROJECT_BOARD_TOKEN` fallback, defaults schedule/dispatch to `mode: programme`; transient-error retry |
| #4151 | #4146 | OPEN | BLOCKED (9 pending: walk-gate, proof …) | the five lineage-migration branches in one batch: session contract (`CLAUDE.md`, skills, `03-DELIVERY.md`, `07-BDD-DELIVERY.md`), `issue_structure_rework.py`, `wp_anchor_issues.py`, `in_flight_pr_rework.py`, `in_flight_map.py`, `work_package_migration_notice.py`, evidence JSONs |
| #4162 | #4160 | OPEN | BLOCKED (3 pending) | the 27 owner decision answers in the A4 owner request + dossier (author `app/nonagenticai-claude`) |
| #4163 | #4157 | OPEN | BLOCKED, 1 check failing | `docs/plans/architecture/owner-decisions-2026-12-27.md` + structural consequences to A3/A2/capability model (author `georgiedekker`; contains #4162's answers commit `5fc8cc306b`) |
| #3845 | #3840 | OPEN | — | post-reset U2 ledgers, receipts, study record, seed |
| #4152 | #4149 | OPEN | — | `fetch-issues.sh` truncation at 2,000 issues |
| #3824 | #3723 | OPEN | — | wave-2 acceptance truth (closes 9 issues already closed by #3780) |
| #4161 | — | OPEN | — | registry refresh (automation) |

Merged on main and relevant: **#3804** (ADR 0043 + `work_package_lineage.py` + plan), **#3836**
(`project_board.py` + `project-board.yml`), **#3838** (backfill mapping / lineage report), **#3810**
(A3 plan), **#3815** (A4 dossier + recorder + owner request), **#3798** (R2 sequencing mechanics),
**#3812** (U2 record reset runner), **#3846** (registry pagination).

## (a) Lineage consistency

### On main

- **ADR 0043 is still `Proposed`** on main: `docs/decisions/0043-work-package-pr-lineage.md:3`
  (`**Status:** Proposed`). The `Accepted` status and the adoption record exist only in PR #3847.
- **`scripts/ci/work_package_lineage.py` is on main** (1857 lines, from #3804) with
  `EFFECTIVE_SINCE = "2026-12-27"` (:63), `EFFECTIVE_SINCE_TS = "2026-12-27T00:00:00Z"` (:64),
  `parse_branch` (:171), `multiplicity_gaps` (:1008), `lineage_verdict` (:1206), `project_board`
  (:1490), plus `scripts/ci/tests/work_package_lineage.sh`. #3838 added the backfill mapping.
- **A3 plan on main:** `docs/plans/architecture/a3-remediation-plan.json` — 80 projects, 14
  tranches, 534 WBS nodes (160 phase / 294 work_package / 80 deliverable), 203 typed project
  `needs` edges, 3,155 WBS `needs` edges, 27 `owner_decisions` rows (all `pending-owner`).
- **A4 dossier / recorder / owner request on main** (`docs/plans/architecture/a4-acceptance-dossier.md`,
  `a4-owner-decision-request-2026-12-26.md`, `scripts/programme-rebaseline-record.py`). On main the
  request still reads "None is decided" and the verification JSON records `acceptance.status:
  unsigned` — both pre-date the 2026-12-27 owner answers.
- **No gate imports `work_package_lineage`** on main: `git grep work_package_lineage origin/main`
  hits only docs, `project-board.yml` (path filter) and `issues.json`. `pr_contract.py`,
  `audit-programme-conformance.py` and `board.py` contain no `duplicate_work_package_pr` /
  `task_pr_forbidden` / `wp_branch_claim` / `LINEAGE_SINCE` symbol; `issue_contract.py` has the
  R2 sequencing `wp:` checks (from #3798) but no lineage gate. All of that is PR #3847.
- **Record-side actions are not on main and not live:** `actions.list` in the deployed service
  returns 1,511 actions and **none** matching `work_package` / `wbs_dep` / `definition_job`
  (PR #3841, open).

### Live record (read-only, `conveyor admin action invoke`)

- The owner **published the A4 acceptance decision** on 2026-12-27T06:18:36Z: document
  `01a2b624-a0d3-70da-9ec6-4f81a72ea9bc`, "Programme re-baseline decision — 2026-12-26 re-baseline
  accepted (CR-A4-01)", category `decision`, active (meta `change_control: CR-A4-01`,
  `decision_date: 2026-12-27`). It records the owner direction "ensure all of the program is fully
  restructured".
- The record is **partially re-baselined**:
  - `tranches.list` (include_retired): 18 rows — **0–13 `planned`** with the A3 content (tranche 0
    exit criteria name `C-04; B4, B5, B8-LIVE-GEMBA`, the A3 tranche 0; the pre-A3 snapshot tranche
    0 had a different project list) and **14–17 `retired`**. Tranche 0: `state: planned`,
    `authorised_at: null`, `baseline_ref: null`.
  - project `meta.tranche` matches the A3 plan for the sampled projects (A1 → 4, GEMBA-WALK → 0,
    M3 → 2; A1 was tranche 13 pre-A3).
  - A1 has a draft architecture contract (`architecture.contracts_list`), created from the A4 plan.
  - **Not applied:** the **WBS skeleton** — live `wbs.list` still returns the old shape: A1 = 9
    `phase` nodes, 0 `work_package` (A3: 5 WP / 2 phase / 1 deliverable); GEMBA-WALK = 9 phase /
    9 WP / 5 deliverable (A3: 4 WP / 2 phase / 1 deliverable); M3 = 9 phase + 1 milestone (A3: 3 WP
    / 2 phase / 1 deliverable). **Scope baselines:** `baselines.list` for A1 = `[]` (the 80 scope
    baselines are absent). **Programme baselines:** the three (management/governance/boundary) are
    still the 2026-11-21 rows — not re-recorded. **Tranche 0 is not authorised.**
  - The committed record the hierarchy gate reads (`docs/design/data/issues.json` / design-pack
    snapshot) is still pre-A3: 83 projects / 18 tranches / 54 work packages; 28 projects differ
    from the A3 tranche (PR #4151 in-flight map §Live record drift). The served snapshot
    (`/design/data/msp.json`) is `generated_at 2026-12-25T18:25:06Z`: 18 tranches, 177 WBS nodes.
- **27 decisions:** the owner's 27 answers (OD-01…OD-44, DEC-*, ADR-0043-1…5) exist only in the
  two open PRs #4162 and #4163 (`docs/plans/architecture/owner-decisions-2026-12-27.md` in #4163).
  They are **not on main** and **not in the live record** (the only two published decision
  documents are the 2026-12-25 remediation decision and the CR-A4-01 acceptance; no
  owner-decisions document). PR #4162 and #4163 are two PRs for the same recording unit (#4163
  contains #4162's answers commit).
- **Seed alignment is NOT done:** `seed/programme.json` on main has 75 projects;
  `seed/programme-definition.json` has 17 tranches / 12 benefits / 16 links / 4 jobs (A3: 80
  projects / 14 tranches). Issue #4148 ("re-baseline the frozen seed and definition to the A3
  plan") is OPEN, claimed, no PR; no open PR touches `seed/`.

**Verdict (a): PARTIAL.** On main: A3 plan + pure resolver + A4 dossier/recorder. Missing on main:
ADR acceptance + gate wiring (#3847), record-side actions (#3841), the 27 decisions (#4162/#4163),
seed alignment (#4148). Missing live: the WBS skeleton, scope baselines, re-recorded programme
baselines, tranche 0 authorisation, committed record regeneration.

## (b) A work package is one PR

- **Rules exist on main, offline only:** `work_package_lineage.py` implements
  `duplicate_work_package_pr` and `task_pr_forbidden` (`multiplicity_gaps` :1008,
  `lineage_verdict` :1206), the branch convention `wp/<project-key>-<wp8>-<slug>` (`WP_BRANCH_RE`,
  `parse_branch` :171) and the grandfather boundary `EFFECTIVE_SINCE = "2026-12-27"` (:63). The
  offline harness `scripts/ci/tests/work_package_lineage.sh` is on main but **not wired into the
  early gate** on main (PR #3847 adds it).
- **Enforcement is in PR #3847 (open):** `pr_contract.py` gains `lineage_pr_gaps` with
  `duplicate_work_package_pr` and `task_pr_forbidden`, `LINEAGE_SINCE = date(2026, 12, 27)`;
  `issue_contract.py` gains `lineage_gaps` / `issue_work_package_identity` / `LINEAGE_SINCE`;
  `board.py` gains `wp_branch_claim` and the `wp/...` branch resolution; the conformance audit
  gains the three detectors. None of this is on main.
- **Repo hooks unchanged and no PR changes them:** `.claude/hooks/block-unissued-pr.py:53`
  `HEAD_RE = ^issue/[0-9]+-.+` (denies a `wp/...` head), `block-unready-claim.py:53-54`
  `BRANCH_PREFIX = "issue/"` (a `wp/...` branch skips the DoR gate), `block-over-cap-lane.py:44`
  likewise; `block-unmerged-close.py` does not cover `work-package`/`task`. No open PR touches
  `.claude/hooks/**` (checked all open PRs). The PR #4151 evidence file
  `docs/evidence/work-package-lineage/2026-12-27-hook-gate-conflicts.md` records these conflicts and
  assigns the hook changes to the gate-wiring lane (#3834) — PR #3847 does not contain them.
- **`wp/**` preflight** is only in PR #3837 (open); `.github/workflows/preflight.yml:28` on main
  still lists `['issue/**', 'lane/**', 'slice/**']`.
- **The old habit is still observable live:** 7 open PRs on `issue/<n>-slug` branches carry no
  `wp:` labels (in-flight map list (a): #3822, #3824, #3837, #3841, #3845, #3846, #3847); PRs
  #4162 and #4163 are two open PRs for the same 27-decision recording; PR #3824 closes 9 issues
  already closed by #3780; PR #4151 is itself a batch PR closing 6 issues.

**Verdict (b): PARTIAL.** The rule is implemented and tested offline on main; no gate enforces it
yet (PR #3847), the hooks still refuse `wp/...`, preflight does not run on `wp/**` (PR #3837), and
duplicate-PR cases are still being opened.

## (c) A project is a GitHub Project

- **Board live:** org `nonagenticai`, Projects v2 **#2 "conveyor programme"**, private, created
  2026-12-27T06:20:26Z by `georgiedekker`, updated 07:15:40Z. **297 items** = 289 `work-package`
  anchors + 3 non-anchor unit issues (#2042, #3023, #4146) + 5 draft items (the 5 S06a work
  packages without an anchor). Fields: Project, Tranche, Work package, State (Ready/In delivery/
  Blocked/Accepted/Cancelled), Delivery PR, PR link, Scenarios, Tasks, Acceptance, Owner; sample
  rows are populated (e.g. `State: Ready`, `Project: ARCH-BIZ`, `Work package: <uuid>`). The 294
  item count quoted in the task is now 297 (the 3 extra unit issues and the 5 drafts).
- **Automatic update does NOT work:**
  - `project-board.yml` on main (`#3836`) defaults `mode: projects` (:49) and gates on the
    repository secret `PROJECT_BOARD_TOKEN` (:111/:130) — that secret does not exist (repo secrets:
    `CI_BOT_APP_ID`, `CI_BOT_APP_PRIVATE_KEY`, `CODING_GATE_TOKEN`, `CONVEYOR_HOST`,
    `CONVEYOR_SSH_KEY`, `INFERENCE_ROUTER_TOKEN`). On main the workflow would fail closed.
  - **Zero schedule runs ever** (`gh run list --event schedule` → `[]`; the cron is best-effort
    and GitHub drops it). Run history: the PR fixtures run (green) and two `workflow_dispatch` on
    PR #4159's branch (07:11Z, 07:16Z) — both **failed** at the sync step: the ci-bot App token
    minted (`APP_TOKEN_OUTCOME: success`, `source=app`) but `project_board.py` refused with
    `owner 'nonagenticai' reports viewerCanCreateProjects=false — the token can read the
    organisation but cannot create Projects v2 boards` (exit 2, `DRY_RUN=true`). The check
    (`scripts/ci/project_board.py:931,1209`) is not relaxed in #4159.
  - The board was populated by a manual/agent run using the owner's account, not by the workflow.
- **PR #4159 (open, BLOCKED)** adds the App-token mint (`permission-organization-projects: write`),
  the fallback and defaults schedule/dispatch to `mode: programme`. **Conflict:** the recorded owner
  decision `ADR-0043-1` (2026-12-27, PR #4162/#4163) says **"One Projects v2 board per conveyor
  project"**; the live board is the single programme board and #4159 makes `programme` the
  workflow default. Either the decision or the implementation has to be reconciled.

**Verdict (c): PARTIAL.** The board exists and is populated; the automated sync is not working and
its default topology contradicts the recorded decision.

## (d) CI runner time

- On main: `ci-public.yml` concurrency (:51–56) already puts every code `pull_request` run in one
  shared per-PR group with `cancel-in-progress: true` (edited runs excluded); `web.yml` concurrency
  (:29–33) cancels superseded PR runs (not main / merge_group). That predates the restructure.
- **PR #3837 (open, BLOCKED)** adds the rest of the budget: `wp/**` in `preflight.yml`, the
  ci-public body-edit duplicate-run skip, the `web.yml` superseded-head guard, `workflow_gates.json`
  updates (incl. `issue-integrity.yml`, `project-board.yml`), and the `03-DELIVERY.md` budget text.
- **Merge queue is still ALLGREEN/build-3** — live ruleset 27178695 (`main`):
  `{"grouping_strategy":"ALLGREEN","max_entries_to_build":3,"max_entries_to_merge":5,
  "merge_method":"SQUASH","min_entries_to_merge":3,"min_entries_to_merge_wait_minutes":10}`.
  The owner decision `ADR-0043-5` (2026-12-27) says "Move the merge-queue ruleset to
  HEADGREEN/build-1 at the A4 re-baseline" — not applied (and a ruleset change is not a PR).

**Verdict (d): PARTIAL.** Per-PR supersession exists; the duplicate-run guards and `wp/**` preflight
are in an open PR; the queue decision (HEADGREEN/build-1) is not applied.

## (e) In-flight map, issue rework, session alignment

- **Batch PR #4151 is OPEN** (BLOCKED, 9 pending checks). Nothing in it is on main: `CLAUDE.md`,
  skills, `03-DELIVERY.md`, `07-BDD-DELIVERY.md`, `in_flight_map.py` + snapshot/map, the rework
  scripts, the migration notice script, the evidence JSONs.
- **Anchors live:** 289 issues carry label `work-package` (all open; 289 total), each with
  `wp:<uuid>` + project-key label + milestone `T<tranche>` (verified on live samples; labels
  `work-package` and `task` exist; 5 S06a work packages have no anchor, retired-excluded). The
  anchors are live because the `wp_anchor_issues.py` run was executed (evidence in PR #4151:
  `wp-anchor-issues-2026-12-27.json`: created 288, existing 1, failed 0).
- **Task links are partial:** 0 issues carry the `task` label; 0 `task` issues exist; 131 open
  `unit` issues, 20 with a `wp:` label; 12 native sub-issue links exist (10 under anchor #4045,
  1 under #4024, 1 under #4015); the issue-rework run reports `link_subissue: planned 0, applied 0`.
  The in-flight map classifies only 1 item as `task_issue`. So the anchor→task nesting is not
  established for the rest.
- **Notice posted:** `docs/evidence/work-package-lineage/2026-12-27-migration-notice.json` — marker
  `<!-- work-package-lineage-migration-2026-12-27 -->`, 33 targets (25 claimed issues + 8 open PRs),
  32 already present, 1 posted, 0 missing. Verified live: comment on issue #1163
  (2026-12-26T23:40:03Z) and on PR #3847 (2026-12-26T23:40:00Z), author `nonagenticai-claude`.
- **Issue rework applied nothing:** `issue_structure_rework` summary: 440 open issues examined;
  outcomes unchanged 289, unmatched 116, ambiguous 1, protected 30, not_unit 4; `changed 0`,
  `actions_planned_total 0`, `gh_write_calls 0`. The 116 unmatched + 1 ambiguous issues are not
  reworked.
- **In-flight PRs are not reworked:** the map's list (a) names 7 open PRs to reterm/relabel; all 7
  still use legacy `issue/<n>-slug` branches and carry no `wp:` labels; the PR-rework is a report
  only (no reterm, no label).
- **Sessions not aligned on main:** `CLAUDE.md:13` on main still says "One issue = one branch
  `issue/<n>-<slug>` = **exactly one PR**" and the "CI budget is 2 full runs per issue" wording
  (:17); the skills still describe the issue-branch flow. Those edits are only in PR #4151. The
  hooks still enforce the old flow (see (b)).
- **In-flight map:** in PR #4151 only (snapshot 2026-12-27T06:06:07Z, main@fd5d04e09b): 156 items
  mapped (8 PR, 26 issue, 122 branch); 294 work packages / 289 anchored; 27 pending decisions;
  89 stale/superseded items; 49 unmatched needing an owner decision; 3 duplicate groups.

**Verdict (e): PARTIAL.** Anchors and the notice are live; the batch PR, the issue rework, the
PR rework and the session-contract alignment are not merged/applied.

## Ordered gaps to close for "fully restructured"

1. **Merge PR #3847** — ADR 0043 `Accepted` with the five adoption decisions, the claim-gate / PR
   contract / conformance / early-gate wiring. It is CLEAN and 45 checks green; it is the one
   change that makes (a) and (b) enforced rather than documented.
2. **Merge PR #3837 and PR #4151** (both BLOCKED) — `wp/**` preflight and duplicate-run guards; the
   session contract (`CLAUDE.md`, skills, delivery docs), the rework tooling and the in-flight map.
3. **Wire the repo hooks** (`.claude/hooks/block-unissued-pr.py`, `block-unready-claim.py`,
   `block-over-cap-lane.py`, `block-unmerged-close.py`, issue-integrity) to `wp/**`,
   `work-package` and `task` — no PR exists for this today; until then a `wp/...` branch is denied
   and a `wp/...` claim skips the DoR gate.
4. **Merge PR #3841 and deploy** the record-side actions (WBS needs edges, `work_package_acceptance`
   v1, programme-definition jobs), then **finish the A4 recording on the live record**: WBS skeleton
   (294 WP / 160 phase / 80 deliverable + 3,155 needs edges), 80 scope baselines, re-recorded
   programme baselines, tranche 0 authorisation — and regenerate the committed record
   (design-pack-data / `docs/design/data`), still pre-A3 83 projects / 18 tranches / 54 work
   packages.
5. **Record the 27 owner decisions in-tree** — collapse the duplicate #4162/#4163 into one PR,
   merge it, apply the structural consequences (C-23, C-24, PROMPT-PARTS, M3 open, M7 narrowed,
   MinIO stays, 3 probes, 9 orphan phases re-homed), and publish the decisions as a decision
   document if the A4 recorder needs them.
6. **Seed alignment** — issue #4148: `seed/programme.json` (75 → 80 projects) and
   `seed/programme-definition.json` (17 → 14 tranches, 294 work packages).
7. **Project board automation** — merge PR #4159; fix the token path so a sync actually succeeds
   (the App token mint works but `project_board.py`'s `viewerCanCreateProjects` check refuses it /
   the org permission is not effective); reconcile the topology with owner decision ADR-0043-1
   (one board per project vs the single programme board the workflow now defaults to); make the
   schedule actually run (cron is dropped — use a dispatch/trigger or a workflow_run).
8. **Apply owner decision ADR-0043-5** — change ruleset 27178695's merge queue from
   ALLGREEN/`max_entries_to_build: 3` to HEADGREEN/`max_entries_to_build: 1` at the A4 re-baseline
   (live ruleset change, not a PR).
9. **Finish the issue/PR rework** — the 116 unmatched + 1 ambiguous open issues, the 7 in-flight
   PRs (reterm/relabel to work-package PRs), the `task` label on task issues and the remaining
   sub-issue links, and the 5 S06a work packages with no anchor (or confirm retired-excluded).
10. **Clean the duplicate-PR habit** — close the superseded one of #4162/#4163; once #3847 is
    merged the PR contract will refuse `duplicate_work_package_pr` / `task_pr_forbidden` for new
    PRs (grandfather boundary 2026-12-27T00:00:00Z).
