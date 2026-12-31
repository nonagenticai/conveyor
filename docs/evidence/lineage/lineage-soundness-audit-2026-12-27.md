# Lineage soundness audit — 2026-12-27

**Auditor:** independent audit session (read-only on the shared root; report in this worktree branch).
**Measured at:** 2026-12-27T07:31Z.
**Baseline:** `origin/main@611ddc6982951c4e6f7917aa2a57dafca13a5233`;
`docs/plans/architecture/a3-remediation-plan.json` blob `bdad8dcdf359446a5c8b6b27404083d48a2375d6`
(schema `conveyor-remediation-plan/v1`: 80 projects, 14 tranches, 294 `work_package` nodes,
203 project `needs` edges, 3,155 WBS `needs` edges — `from` = dependent, `to` = prerequisite);
ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md` blob `f2f41c26337ff5fff1f2fe7e5da69a118280e4f5`.
**Live inputs:** `gh api repos/nonagenticai/conveyor/issues?state=open` (PRs filtered out),
GraphQL `parent` / `subIssues`, org Projects v2 board #2 (`conveyor programme`), org projects list,
repo ruleset 27178695. The live state is drifting (issues/labels were being applied during the
audit); counts are the 07:31Z snapshot.

## Verdict

| # | Check | Verdict |
|---|---|---|
| 1 | Anchors (labels, milestone, title convention) | **PASS** |
| 2 | Coverage (294 WPs ↔ 289 anchors, no dups, S06a exclusion) | **PASS** |
| 3 | Task issues (resolve to anchor, native sub-issue, not a second anchor) | **FAIL** (D1–D4) |
| 4 | Labels / milestones vs plan project & tranche | **FAIL** for task issues; anchors PASS (D5) |
| 5 | Projects v2 board (`conveyor programme`, org #2) | **FAIL** — 3 extra items; otherwise PASS (D6, D7) |
| 6 | 27 owner decisions recorded 2026-12-27 | **FAIL** — not reflected on `main` (D8–D10) |

## 1. Anchors — PASS

289 open `work-package` issues (0 closed). All 289:

- carry exactly one `wp:<uuid>` label, a valid UUID, distinct, and each matches an A3
  `work_package` node;
- carry the project-key label of that node's project (no missing, no wrong, no extra project-key
  label);
- carry milestone `T<tranche>` equal to the plan project's `meta.tranche` (0 mismatches);
- carry a title matching the **live** convention `WP <wp8> <PROJECT-KEY> — <WPName>` (289/289;
  wp8, key and name match the plan);
- carry no other labels (only `work-package`, `wp:<uuid>`, project key) and no assignee.

**Title convention in flight:** the owner's new readable convention
(`T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <uuid8>`) is **not live
yet**: 0 anchors use it. Issue #4164 is claimed (`issue/4164-readable-wp-task-titles`,
`0c090f03a9` claim commit only — no code or live retitle). The 289 live anchors are internally
consistent under the current convention.

*Observation (cosmetic):* project-key labels for `T0`–`T20`, `S02`…`S21`, etc. are pre-existing
labels whose descriptions read "V2 slice T<n>" / "Slice plan S<n>" (e.g. `T9` = "V2 slice T9").
They work as project-key labels (name == key) but collide with the slice label of the same name.

## 2. Coverage — PASS

- Plan has 294 `work_package` nodes; 289 have an anchor (98.3%).
- The 5 without an anchor are exactly the 5 S06a work packages (`d42e5e72`, `78491f8b`,
  `8843dfdd`, `f55ab18b`, `1464a8c0`). S06a's plan project `status` is `archived`; the anchor
  script `scripts/ci/wp_anchor_issues.py` excludes archived/retired/superseded projects
  (`retired_excluded=5`, `retired_projects=[S06a]` in
  `docs/evidence/lineage/wp-anchor-issues-2026-12-27.json`). **Confirmed retired-excluded.**
- 0 duplicate anchors (289 distinct wp UUIDs), 0 anchors for a non-existent WP, 0 project/tranche
  mismatches.

## 3. Task issues — FAIL

Snapshot: **131 open `unit` issues; 20 carry a `wp:` label** (15.3%), **111 carry none**.
None of the 20 is a second anchor (all lack `work-package`).

- **Resolution to an anchor (18/20):** 18 resolve to an A3 WP anchor. **2 do not**: `#4155`
  (`wp:01a1fdd8-cf24-737d-a364-b0bdc88eac00`, PLATFORM) and `#4158`
  (`wp:01a26f28-ed8e-7c0e-a1d3-5f958eeecd58`, T20) carry `wp:` labels for **snapshot
  `work_package` UUIDs** (`docs/evidence/architecture/a3-snapshot-input-2026-12-25.json`) that are
  not among the 294 A3 work packages and have no anchor. (The wp label was applied by
  `nonagenticai-claude[bot]` at 07:04Z on #4155 and by `georgiedekker` at 07:09Z on #4158.)
- **Native sub-issue link (12/20):** 10 are sub-issues of anchor 4045 (`3736, 3832, 3834, 3835,
  3848, 3849, 3850, 3851, 3852, 4146`), plus `2042 → 4024` and `3023 → 4015`.
- **Parent conflict with a rollup (4/20):** `656 → 1286` (T9 rollup), `2166 → 3403` (T10 rollup),
  `2484 → 2415` (T15 rollup), `3326 → 3404` (T11 rollup). The assignment report recorded these as
  `skipped:parent_conflict:<rollup>`; they are not linked to their anchors (4036, 4057, 3926, 4067).
- **No parent link (4/20):** `4155`, `4158`, and the two newest `4157`, `4164` (both
  `wp:9c5ba6b7` → anchor 4045, not yet linked as sub-issues).
- **`task` label:** 0 of the 20 carries the ADR 0043 `task` label — they carry `unit` + `wp:` +
  `status:*` (and project labels). The `task` label exists in the repo with 0 issues.
- **Unassigned open units (111):** 82 `ambiguous` (candidate WPs listed, content review
  inconclusive), 29 `not_a_wp` (not a work-package deliverable — rollups, programme records).
  From `docs/evidence/lineage/issue-wp-assignment-2026-12-27{,-part2}.json`, reconciled to the
  live set (0 unclassified).

## 4. Labels / milestones — anchors PASS, tasks FAIL

- Anchors: 0 mismatches (see §1).
- Task milestones not re-derived to the A3 tranche: `#3326` wp T11 (plan tranche 1) milestone
  `T11`; `#2166` wp T10 (plan tranche 4) milestone `T10`; `#3023` wp S16 (plan tranche 7)
  milestone missing; `#2484` wp M5T (plan tranche 1) milestone missing. (`#4158` milestone `T10`
  vs plan T20 tranche 5 — the A3 plan re-derived T20 10→5; its wp is a snapshot WP, not in the
  plan. `#4155` milestone `T0` matches plan PLATFORM tranche 0.)
- Extra project-key-shaped label `T9` (the slice label) on `#2042` (wp project S18) and `#656`
  (wp project S21); milestone `T9` matches those WPs' plan tranche 9.

## 5. Projects v2 board — FAIL (3 extra items; rest PASS)

Board: org project **#2 `conveyor programme`** (private), **297 items** at 07:31Z.

- **294 WP rows** = the 294 plan WPs exactly: 289 anchor issues + 5 S06a draft issues; distinct
  `Work package` values = 294; none missing, none duplicated; `Project`/`Tranche` fields match
  the plan on all 294.
- **3 extra items:** issues `2042`, `3023`, `4146` (open task issues) with only `Title`/`Status`
  ("In Progress") and no `Project`/`Work package`/`State`/… fields. Added by
  `github-project-automation[bot]` at 07:15:09–07:15:41Z right after their `wp:` labels were
  applied — the board has the **"Auto-add sub-issues to project"** workflow enabled. This
  contradicts `docs/plans/project-board-layout.md` §2 (task issues are not board rows; they are
  counted on the anchor's `Tasks` field).
- **States:** 56 `Ready`, 238 `Blocked` — **0 mismatches** against the plan's `needs` graph
  (Blocked iff the WP has any `needs` prerequisite and all 294 are `open`/unaccepted; Ready = the
  56 WPs with no `needs` edge). Matches the layout doc's expected 56/238.
- **Fields populated on all 294:** `Project`, `Tranche`, `Work package`, `State`, `Acceptance`
  (e.g. "0/31 scenarios; …"), `Scenarios` (`0/0`), `Tasks` (`0`). Null on all 294: `Delivery PR`,
  `PR link`, `Merge SHA` (no PRs exist) and `Owner` (the A3 plan carries no owner field — null per
  the layout doc, not a defect).
- **S06a draft items:** 5 draft items for the archived S06a project's retired-excluded WPs
  (State `Blocked`) — the board projects them while the anchor pipeline excludes them.
- `Tasks` is 0 on every row because no issue carries the `task` label (§3).

## 6. 27 owner decisions (2026-12-27) — FAIL (not reflected on main)

The 27 answers are recorded **only in unmerged PRs** #4162 (answers in
`a4-owner-decision-request-2026-12-26.md` §3) and #4163
(`issue/4157-owner-decisions-record`: all 27 `decided` + structural consequences). On
`origin/main@611ddc6982`:

- plan `owner_decisions`: 27, **all `pending-owner`**; 80 projects / 294 WPs; **no C-23 / C-24**;
  no `RESEARCH` / `PROMPT-PARTS` projects; orphan-phases disposition `cancel-pending-owner`;
  `a2-trace-matrix.json` still carries `OD-42` disposition `retire` (`state: pending-owner`);
  `design-pack-data` snapshot has no C-23/C-24/RESEARCH/PROMPT-PARTS.
- Anchors reflect the pre-decision plan (289). After #4163 merges the plan has **85 projects /
  310 WPs** (16 new WPs: PROMPT-PARTS 4, OPENPLANNER-V2-DEMO-PACKAGE-ASSE 4,
  PROCESS-FLOW-PROBE-2026-12-24 4, RESEARCH 2, BLOG-B-023-… 2; C-23 Research RQ-15, C-24 HR
  staffing RQ-16; OD-42 reverses retire — MinIO stays in scope (C-16); existing 294 WPs,
  tranches and needs edges unchanged). The 16 new WPs will have **no anchor**.
- **DEC-ORPHAN-WBS:** the owner answer named no owning project; PR #4163 derives **T9** (TOGAF ADM,
  C-02), flagged for A4 confirmation. The brief's "re-home to M5V" does **not** match the recorded
  decision (no M5V reference in `owner-decisions-2026-12-27.md`).
- **ADR-0043-1** (one Projects v2 board per project) is not live: only the single `conveyor
  programme` board #2 exists (plus the pre-existing #1 `conveyor system roadmap`); no per-project
  boards.
- **ADR-0043-5** (merge queue HEADGREEN/build-1) not applied: main ruleset 27178695 is still
  `ALLGREEN`, `max_entries_to_build: 3`, `min_entries_to_merge: 3`, wait 10 min (answer says at
  the A4 re-baseline).
- **ADR-0043-4:** `origin/main` project-board workflow still reads `PROJECT_BOARD_TOKEN` only;
  PR #4159 (open) moves it to the ci-bot App token.

## Defects

| ID | Defect | Issue(s) | Fix by |
|---|---|---|---|
| D1 | 2 task issues carry `wp:` labels for snapshot work-package UUIDs not in the A3 plan and with no anchor | `#4155`, `#4158` | claiming sessions (re-label to the A3 WP once the snapshot↔A3 mapping is decided, or create an anchor), programme office |
| D2 | 4 task issues are parented to tranche rollups, not their anchors | `#656`→1286, `#2166`→3403, `#2484`→2415, `#3326`→3404 (anchors 4036, 4057, 3926, 4067) | programme office (decide rollup-vs-anchor parent rule, then re-parent) |
| D3 | 4 task issues with `wp:` label have no parent link | `#4155`, `#4158`, `#4157`, `#4164` | claiming sessions / programme office (link as sub-issue of the anchor; 4157/4164 → 4045) |
| D4 | 0 of 20 task issues carry the ADR 0043 `task` label (they carry `unit`); board `Tasks` field is 0 on all 294 rows | all 20 task issues | programme office (label `task`; board projection reads it) |
| D5 | 4 task milestones disagree with the A3 plan tranche | `#3326` (T11→T1), `#2166` (T10→T4), `#3023` (missing→T7), `#2484` (missing→T1) | programme office |
| D6 | Board has 3 extra items (task issues) from the "Auto-add sub-issues to project" workflow; 297 items vs 294 | board #2; `#2042`, `#3023`, `#4146` | owner (disable the board workflow); programme office (remove the 3 items — the sync never deletes extras) |
| D7 | Board carries 5 S06a draft items for the archived/retired-excluded S06a WPs (State Blocked) while anchors exclude them | board #2 | programme office / owner (exclude S06a from the projection or accept) |
| D8 | 27 owner decisions not applied on `main`: plan still 27 pending-owner, 80 projects/294 WPs, no C-23/C-24, orphan `cancel-pending-owner`, OD-42 `retire`; PRs #4162/#4163 open; after merge 16 new WPs have no anchors | PRs `#4162`, `#4163`; `#4157`, `#4160` | programme office / owner (merge the decision PRs; create anchors for the 16 new WPs) |
| D9 | Board topology is the single programme board, not one board per project (ADR-0043-1 answer) | board #2 | programme office (migrate when decided) |
| D10 | Project-key label `T9` collides with the "V2 slice T9" label; extra `T9` label on `#2042`, `#656` | labels | cosmetic — programme office |

## Evidence summary

- `gh api repos/nonagenticai/conveyor/issues?state=open` → 445 open issues; 289 `work-package`
  anchors; 20 `wp:`-labelled non-anchor (task) issues; 131 `unit` issues (20 with `wp:`, 111
  without).
- GraphQL `issue.parent` for the 20 tasks: 12 = anchor, 4 = rollup, 4 = null.
- GraphQL `organization.projectV2(number:2)`: 297 items (292 ISSUE + 5 DRAFT_ISSUE), fields
  Project/Tranche/Work package/Delivery PR/PR link/State/Owner/Acceptance/Merge SHA/Scenarios/
  Tasks; State counts Ready 56 / Blocked 238.
- `gh api repos/nonagenticai/conveyor/rulesets/27178695`: merge_queue ALLGREEN,
  max_entries_to_build 3, min_entries_to_merge 3.
- Plan comparison: `origin/main` vs `origin/issue/4157-owner-decisions-record` (PR #4163).
