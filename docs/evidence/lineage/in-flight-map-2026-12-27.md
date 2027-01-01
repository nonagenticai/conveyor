# In-flight work lineage map — 2026-12-27 (ADR 0043)

Generated from `docs/evidence/lineage/in-flight-snapshot-2026-12-27.json` (collected **2026-12-27T06:06:07Z**, `main@fd5d04e09b22`) and the A3 plan `docs/plans/architecture/a3-remediation-plan.json` (sha256 `110bb74d0137…`).

Effective date of the work-package identity: `2026-12-27T00:00:00Z`; window 48 h; stale threshold 24 h. The map is deterministic from the snapshot (`python3 scripts/ci/in_flight_map.py --check`); it mutates no GitHub object.

## Key numbers

| Measure | Value |
|---|---:|
| A3 projects / tranches / work packages | 87 / 14 / 323 |
| A3 work packages anchored | **289** of 323 (289 anchor issues, 289 compliant, 0 unlinked) |
| A3 typed needs edges (project / WBS) | 203 / 3155 |
| Pending A3 owner decisions | 0 |
| Open PRs | 8 |
| Open unit issues in scope (claimed: 25, created in window: 21) | 26 of 126 open units |
| Remote branches (total / in window / branch items) | 121 / 57 / 113 |
| Local worktrees (total / in-repo / local-only branches) | 84 / 73 / 9 |
| Rescue archive branches excluded | 234 |
| **Items mapped** (PR 8 · issue 26 · branch 122) | **156** |

### Dispositions, compliance and resolution

| Disposition | Count | | Compliance | Count | | Resolution | matched / ambiguous / unmatched |
|---|---:|---|---|---:|---|---|
| `in_flight_wp_pr` | 44 | | `compliant` | 19 | | project | 110 / 2 / 44 |
| `task_issue` | 1 | | `grandfathered` | 134 | | work package | 0 / 0 / 156 |
| `superseded` | 89 | | `non_compliant` | 3 | | | |
| `non_programme` | 18 | | | | | | |
| `needs_owner` | 4 | | | | | | |

### Explicit lists

| List | Count |
|---|---:|
| (a) PRs to reterm/relabel as work-package PRs | 7 |
| (b) issues needing an anchor or rework | 26 |
| (c) duplicate work-package / lane groups | 3 |
| (d) stale/superseded lanes and claims | 89 |
| (e) unmatched items needing an owner decision | 49 |

### Gap histogram

| Gap | Items |
|---|---:|
| `stale_branch_after_merge` | 64 |
| `work_package_unassigned` | 59 |
| `legacy_branch_name` | 55 |
| `no_wp_label` | 33 |
| `worktree_after_merge` | 32 |
| `stale_lane_no_open_pr` | 21 |
| `issue_not_ready` | 12 |
| `local_only_branch` | 8 |
| `missing_milestone` | 6 |
| `claimed_without_branch` | 3 |
| `milestone_mismatch` | 3 |
| `programme_tranche_mismatch` | 3 |
| `stale_claim_without_branch` | 3 |
| `branch_no_linked_issue` | 2 |
| `multi_project_batch` | 1 |
| `pr_closes_already_closed_issue` | 1 |
| `pr_closes_issue_closed_by_merged_pr` | 1 |
| `project_labels_conflict` | 1 |

## Work-package anchors (ADR 0043)

- Anchor issues in the snapshot: **289**; attached to an A3 work package: **289** of 323; compliant (label `work-package` + one valid `wp:<uuid>` + project key + milestone `T<tranche>`): **289**.
- Work packages with no anchor issue (34): 01a2cd37 2013-THE-RESEARCHER-TOOL-SCHEMAS, e90b570a 2013-THE-RESEARCHER-TOOL-SCHEMAS, c8eaedea BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, 35fcc6f3 BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, 25b87376 OPENPLANNER-V2-DEMO-PACKAGE-ASSE, e2057f8d OPENPLANNER-V2-DEMO-PACKAGE-ASSE, bb827093 OPENPLANNER-V2-DEMO-PACKAGE-ASSE, a4ce6467 OPENPLANNER-V2-DEMO-PACKAGE-ASSE, e4069ae1 PROCESS-FLOW-PROBE-2026-12-24, 12f66bbe PROCESS-FLOW-PROBE-2026-12-24, 011f183b PROCESS-FLOW-PROBE-2026-12-24, 80fc50de PROCESS-FLOW-PROBE-2026-12-24, 23853636 PROMPT-PARTS, 990f74ee PROMPT-PARTS, 7386d18a PROMPT-PARTS, 54bb221f PROMPT-PARTS, 2cce8537 REMED, 84139457 REMED, 57785091 REMED, f4bf0a0d REMED, 43873513 REMED, 73b28e9b REMED, 1327bfd7 REMED, f7daa35f REMED, a1fbd666 REMED, c6b5e8f5 REMED, 0f0df3f4 REMED, eba21c6b RESEARCH, 25d8d84d RESEARCH, 78491f8b S06a, 8843dfdd S06a, 1464a8c0 S06a, f55ab18b S06a, d42e5e72 S06a

## Live record drift

- Target: A3 plan — 87 projects, 14 tranches, 323 work packages.
- Committed record (the one the live hierarchy gate reads): 83 projects, 18 tranches, 54 work packages.
- Projects whose live tranche differs from the A3 tranche: **28**; projects only in the live record: 0.
- the committed programme record the live hierarchy gate reads still carries the pre-A3 83 projects / 18 tranches / 54 work packages; the A3 re-baseline (80 projects / 14 tranches / 294 work packages) is not yet recorded (A4 owner acceptance unsigned).

## (a) PRs that should be retermed / relabelled as work-package PRs

| PR | Branch | Project | Tranche | WP | Disposition | Closes | Gaps |
|---:|---|---|---:|---|---|---|---|
| #3822 | `issue/3817-live-refresh-2026-12-26` | T0 | 0 | — | `in_flight_wp_pr` | 3817 | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3824 | `issue/3723-wave2-acceptance-truth` | — | — | — | `needs_owner` | 3654,3721,3723,3724,3725,3731,3733,3734,3737,3831 | legacy_branch_name, multi_project_batch, no_wp_label, pr_closes_already_closed_issue, pr_closes_issue_closed_by_merged_pr, work_package_unassigned |
| #3837 | `issue/3832-work-package-ci-budget` | T0 | 0 | — | `in_flight_wp_pr` | 3832 | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3841 | `issue/3835-work-package-lineage-record` | T0 | 0 | — | `in_flight_wp_pr` | 3835 | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3845 | `issue/3840-u2-post-reset-ledgers` | T0 | 0 | — | `in_flight_wp_pr` | 3840 | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3846 | `issue/3842-live-registry-pagination-budget` | T0 | 0 | — | `in_flight_wp_pr` | 3842 | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3847 | `issue/3834-work-package-lineage` | T0 | 0 | — | `in_flight_wp_pr` | 3834 | legacy_branch_name, no_wp_label, work_package_unassigned |

- **#3822** — assign the work package from the A3 project candidates (or record a new WP) before reterming; rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates; reterm the PR title to the readable work-package convention (T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>).
- **#3824** — assign the work package from the A3 project candidates (or record a new WP) before reterming; rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates; reterm the PR title to the readable work-package convention (T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>); keep the work-package PR closing the anchor plus the nested task issues.
- **#3837** — assign the work package from the A3 project candidates (or record a new WP) before reterming; rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates; reterm the PR title to the readable work-package convention (T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>).
- **#3841** — assign the work package from the A3 project candidates (or record a new WP) before reterming; rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates; reterm the PR title to the readable work-package convention (T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>).
- **#3845** — assign the work package from the A3 project candidates (or record a new WP) before reterming; rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates; reterm the PR title to the readable work-package convention (T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>).
- **#3846** — assign the work package from the A3 project candidates (or record a new WP) before reterming; rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates; reterm the PR title to the readable work-package convention (T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>).
- **#3847** — assign the work package from the A3 project candidates (or record a new WP) before reterming; rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates; reterm the PR title to the readable work-package convention (T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>).

## (b) Issues needing an anchor or rework

| Issue | State | Project | Tranche | Disposition | Gaps | Recommended actions |
|---:|---|---|---:|---|---|---|
| #1163 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned |
| #2997 | claimed | T0 | 0 | `superseded` | claimed_without_branch, no_wp_label, stale_claim_without_branch, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; resume the claim with a… |
| #3067 | claimed | T17 | 5 | `superseded` | claimed_without_branch, milestone_mismatch, no_wp_label, programme_tranche_mismatch, stale_claim_without_branch, work_package_unassigned | assign an A3 work package of project T17 from candidates (3 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milestone T5 (was … |
| #3069 | claimed | T0 | 0 | `superseded` | claimed_without_branch, no_wp_label, stale_claim_without_branch, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; resume the claim with a… |
| #3350 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned |
| #3736 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3766 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milestone T0 |
| #3767 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milestone T0 |
| #3769 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milestone T0 |
| #3770 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milestone T0 |
| #3771 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milestone T0 |
| #3772 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milestone T0 |
| #3817 | needs-human | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned |
| #3831 | claimed | T0 | 0 | `task_issue` | issue_not_ready, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3832 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3834 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3835 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3840 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned |
| #3842 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3843 | claimed | BLOG-PROGRAMME | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, milestone_mismatch, no_wp_label, programme_tranche_mismatch, work_package_unassigned | assign an A3 work package of project BLOG-PROGRAMME from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; set milesto… |
| #3844 | claimed | BLOG-PROGRAMME | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, milestone_mismatch, no_wp_label, programme_tranche_mismatch, project_labels_conflict, work_package_unassigned | drop the legacy tranche-style project label (candidates: T15, BLOG-PROGRAMME; resolved BLOG-PROGRAMME); assign an A3 work package of project BLOG-PROGRAMME fro… |
| #3848 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3849 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3850 | claimed | T0 | 0 | `in_flight_wp_pr` | legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned |
| #3851 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |
| #3852 | claimed | T0 | 0 | `in_flight_wp_pr` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned | assign an A3 work package of project T0 from candidates (4 listed) or record a new WP; add the wp:<uuid> label once the WP is assigned; rework the body to the … |

## (c) Duplicate work-package / lane groups

- **branch_contains_open_lane** — 6 active branches/PRs carry the same commits (one branch tip is an ancestor of the other)
  - `branch:issue/3766-agent-plan-round` (branch 3766, branch `issue/3766-agent-plan-round`, `in_flight_wp_pr`)
  - `branch:issue/3767-agui-reasoning` (branch 3767, branch `issue/3767-agui-reasoning`, `in_flight_wp_pr`)
  - `branch:issue/3769-router-judge` (branch 3769, branch `issue/3769-router-judge`, `in_flight_wp_pr`)
  - `branch:issue/3770-portfolio-truthful` (branch 3770, branch `issue/3770-portfolio-truthful`, `in_flight_wp_pr`)
  - `branch:issue/3771-media-promotion` (branch 3771, branch `issue/3771-media-promotion`, `in_flight_wp_pr`)
  - `branch:issue/3772-slot-sync-replay` (branch 3772, branch `issue/3772-slot-sync-replay`, `in_flight_wp_pr`)
- **branch_reused_by_multiple_prs** — PR #3824 reuses branch issue/3723-wave2-acceptance-truth that already carried PR(s) [3727]
  - `pr:3824` (pr 3824, branch `issue/3723-wave2-acceptance-truth`, `needs_owner`)
- **pr_overlaps_closed_issue_delivery** — PR #3824 closes 9 issue(s) already closed by a merged PR: #3654 (PR 3780), #3721 (PR 3780), #3723 (PR 3780), #3724 (PR 3780), #3725 (PR 3780), #3731 (PR 3780), #3733 (PR 3780), #3734 (PR 3780), #3737 (PR 3780)
  - `pr:3824` (pr 3824, branch `issue/3723-wave2-acceptance-truth`, `needs_owner`)

## (d) Stale / superseded lanes and claims

| Key | Kind | Branch / issue | Remote | Reason | Age h | Ahead | Worktree |
|---|---|---|---:|---|---:|---:|---|
| `issue:2997` | issue | #2997 | — | `stale_claim_without_branch` | — | — | — |
| `issue:3067` | issue | #3067 | — | `stale_claim_without_branch` | — | — | — |
| `issue:3069` | issue | #3069 | — | `stale_claim_without_branch` | — | — | — |
| `branch:batch/evidence-temp` | branch | `batch/evidence-temp` | True | `stale_lane_no_open_pr` | 105.09 | — |  |
| `branch:batch/evidence-temp2` | branch | `batch/evidence-temp2` | True | `stale_lane_no_open_pr` | 103.93 | — |  |
| `branch:batch/evidence-temp3` | branch | `batch/evidence-temp3` | True | `stale_lane_no_open_pr` | 104.34 | — |  |
| `branch:fix/gate-affected-fail-fast` | branch | `fix/gate-affected-fail-fast` | True | `stale_lane_no_open_pr` | 152.16 | — |  |
| `branch:issue/2214-exemption-fixtures-reaudit` | branch | `issue/2214-exemption-fixtures-reaudit` | True | `issue_closed_by_merged_pr` | 29.57 | 2 | .worktrees/issue-2214 |
| `branch:issue/2221-redis-bus-spec-reaudit` | branch | `issue/2221-redis-bus-spec-reaudit` | True | `issue_closed_by_merged_pr` | 29.55 | 2 | .worktrees/issue-2221 |
| `branch:issue/2227-rwg-report-reaudit` | branch | `issue/2227-rwg-report-reaudit` | True | `issue_closed_by_merged_pr` | 29.52 | 2 | .worktrees/issue-2227 |
| `branch:issue/2235-receipt-spec-reaudit` | branch | `issue/2235-receipt-spec-reaudit` | True | `issue_closed_by_merged_pr` | 29.5 | 2 | .worktrees/issue-2235 |
| `branch:issue/2240-rwg2-report-reaudit` | branch | `issue/2240-rwg2-report-reaudit` | True | `issue_closed_by_merged_pr` | 23.88 | 2 | .worktrees/issue-2240 |
| `branch:issue/2241-s13-plan-spec-reaudit` | branch | `issue/2241-s13-plan-spec-reaudit` | True | `issue_closed_by_merged_pr` | 23.85 | 2 | .worktrees/issue-2241 |
| `branch:issue/2244-t12-evidence-reaudit` | branch | `issue/2244-t12-evidence-reaudit` | True | `issue_closed_by_merged_pr` | 23.83 | 2 | .worktrees/issue-2244 |
| `branch:issue/2345-voices-toolkit-reaudit` | branch | `issue/2345-voices-toolkit-reaudit` | True | `issue_closed_by_merged_pr` | 23.82 | 2 | .worktrees/issue-2345 |
| `branch:issue/3146-pf1-v5-principles` | branch | `issue/3146-pf1-v5-principles` | True | `issue_closed_by_merged_pr` | 127.27 | — |  |
| `branch:issue/3147-capability-domains` | branch | `issue/3147-capability-domains` | True | `issue_closed_by_merged_pr` | 130.89 | — |  |
| `branch:issue/3177-github-channel-sync` | branch | `issue/3177-github-channel-sync` | True | `issue_closed_by_merged_pr` | 130.38 | — |  |
| `branch:issue/3179-development-surfaces` | branch | `issue/3179-development-surfaces` | True | `issue_closed_by_merged_pr` | 130.62 | — |  |
| `branch:issue/3187-toolkit-catalogue-receipts` | branch | `issue/3187-toolkit-catalogue-receipts` | True | `issue_closed_by_merged_pr` | 132.46 | — |  |
| `branch:issue/3189-t18-l2-programme-view` | branch | `issue/3189-t18-l2-programme-view` | True | `issue_closed_by_merged_pr` | 138.73 | — |  |
| `branch:issue/3190-t18-record-reconciliation` | branch | `issue/3190-t18-record-reconciliation` | True | `issue_closed_by_merged_pr` | 141.96 | — |  |
| `branch:issue/3191-t20-walk-organisation-view-preset` | branch | `issue/3191-t20-walk-organisation-view-preset` | True | `issue_closed_by_merged_pr` | 141.78 | — |  |
| `branch:issue/3192-t20-record-reconciliation` | branch | `issue/3192-t20-record-reconciliation` | True | `issue_closed_by_merged_pr` | 130.42 | — |  |
| `branch:issue/3334-contract-drop` | branch | `issue/3334-contract-drop` | True | `issue_closed_by_merged_pr` | 109.73 | — |  |
| `branch:issue/3352-bash32-test-fixes` | branch | `issue/3352-bash32-test-fixes` | True | `issue_closed_by_merged_pr` | 118.73 | — |  |
| `branch:issue/3443-jeveration-price` | branch | `issue/3443-jeveration-price` | True | `issue_closed_no_merged_pr` | 104.86 | — |  |
| `branch:issue/3650-publish-fetch-depth` | branch | `issue/3650-publish-fetch-depth` | False | `local_worktree_issue_closed` | 45.09 | — | .worktrees/issue-3650-publish-fetch-dep… |
| `branch:issue/3653-b023-review-target-citation-manifest` | branch | `issue/3653-b023-review-target-citation-manifest` | True | `issue_closed_by_merged_pr` | 23.1 | 4 | .worktrees/issue-3653 |
| `branch:issue/3654-t10-safet-tranches-15-17` | branch | `issue/3654-t10-safet-tranches-15-17` | True | `issue_closed_by_merged_pr` | 31.44 | 6 | .worktrees/issue-3654 |
| `branch:issue/3655-tenant-services-followups-3` | branch | `issue/3655-tenant-services-followups-3` | True | `issue_closed_by_merged_pr` | 22.55 | 645 | .worktrees/issue-3655 |
| `branch:issue/3665-bevy-game-architecture` | branch | `issue/3665-bevy-game-architecture` | True | `issue_closed_by_merged_pr` | 24.6 | 6 | .worktrees/issue-3665-bevy-game-archite… |
| `branch:issue/3672-bevy-game-programme` | branch | `issue/3672-bevy-game-programme` | True | `issue_closed_by_merged_pr` | 24.59 | 6 | .worktrees/issue-3672-bevy-game-program… |
| `branch:issue/3675-bevy-game-council` | branch | `issue/3675-bevy-game-council` | True | `issue_closed_by_merged_pr` | 24.68 | 5 | .worktrees/issue-3675-bevy-game-council |
| `branch:issue/3676-bevy-game-kanban` | branch | `issue/3676-bevy-game-kanban` | True | `issue_closed_by_merged_pr` | 24.59 | 7 | .worktrees/issue-3676-bevy-game-kanban |
| `branch:issue/3677-bevy-game-project-wall` | branch | `issue/3677-bevy-game-project-wall` | True | `issue_closed_by_merged_pr` | 24.59 | 5 | .worktrees/issue-3677-bevy-game-project… |
| `branch:issue/3681-bevy-game-staffing-contract` | branch | `issue/3681-bevy-game-staffing-contract` | True | `issue_closed_by_merged_pr` | 24.59 | 5 | .worktrees/issue-3681-bevy-game-staffin… |
| `branch:issue/3682-bevy-game-strategy-contract` | branch | `issue/3682-bevy-game-strategy-contract` | True | `issue_closed_by_merged_pr` | 24.59 | 5 | .worktrees/issue-3682-bevy-game-strateg… |
| `branch:issue/3683-bevy-game-runtime` | branch | `issue/3683-bevy-game-runtime` | True | `issue_closed_by_merged_pr` | 24.59 | 8 | .worktrees/issue-3683-bevy-game-runtime |
| `branch:issue/3721-programme-remediation-decision` | branch | `issue/3721-programme-remediation-decision` | True | `issue_closed_by_merged_pr` | 36.06 | 2 | .worktrees/issue-3721 |
| `branch:issue/3728-tranche-reopen` | branch | `issue/3728-tranche-reopen` | True | `issue_closed_by_merged_pr` | 22.43 | 21 | .worktrees/issue-3728 |
| `branch:issue/3731-conformance-baseline-acceptance` | branch | `issue/3731-conformance-baseline-acceptance` | True | `issue_closed_by_merged_pr` | 32.63 | 4 | .worktrees/issue-3731 |
| `branch:issue/3733-verify-project-behavioural-checks` | branch | `issue/3733-verify-project-behavioural-checks` | True | `issue_closed_by_merged_pr` | 22.77 | 4 | .worktrees/issue-3733 |
| `branch:issue/3734-tranche-exit-gate` | branch | `issue/3734-tranche-exit-gate` | True | `issue_closed_by_merged_pr` | 22.75 | 6 | .worktrees/issue-3734 |
| `branch:issue/3735-studio-progress-completion` | branch | `issue/3735-studio-progress-completion` | True | `issue_closed_by_merged_pr` | 31.41 | 8 | .worktrees/issue-3735 |
| `branch:issue/3737-claims-proof` | branch | `issue/3737-claims-proof` | True | `issue_closed_by_merged_pr` | 27.01 | 7 | .worktrees/issue-3737 |
| `branch:issue/3763-licences-python-terms` | branch | `issue/3763-licences-python-terms` | True | `issue_closed_by_merged_pr` | 23.92 | 9 | .worktrees/issue-3763 |
| `branch:issue/3775-registry-refresh-age` | branch | `issue/3775-registry-refresh-age` | False | `local_worktree_issue_closed` | 23.11 | — | .worktrees/issue-3775-registry-refresh-… |
| `branch:issue/3828-scenario-files-binding` | branch | `issue/3828-scenario-files-binding` | False | `local_worktree_issue_closed` | 7.72 | — | .worktrees/issue-3828 |
| `branch:issue/3830-project-board` | branch | `issue/3830-project-board` | False | `local_worktree_issue_closed` | 7.17 | — | .worktrees/issue-3830 |
| `branch:issue/3833-wp-backfill` | branch | `issue/3833-wp-backfill` | False | `local_worktree_issue_closed` | 6.97 | — | .worktrees/issue-3833 |
| `branch:lane/conversation-store` | branch | `lane/conversation-store` | True | `stale_lane_no_open_pr` | 307.97 | — |  |
| `branch:lane/image-broker-timeout` | branch | `lane/image-broker-timeout` | True | `stale_lane_no_open_pr` | 86.02 | — |  |
| `branch:lane/prompt-management-followup` | branch | `lane/prompt-management-followup` | True | `stale_lane_no_open_pr` | 111.66 | — |  |
| `branch:lane/self-development` | branch | `lane/self-development` | True | `stale_lane_no_open_pr` | 87.71 | — |  |
| `branch:lane/site-plan` | branch | `lane/site-plan` | True | `stale_lane_no_open_pr` | 324.67 | — |  |
| `branch:lane/spec-v2-wave2` | branch | `lane/spec-v2-wave2` | True | `stale_lane_no_open_pr` | 139.23 | — |  |
| `branch:local/long-lived` | branch | `local/long-lived` | False | `stale_lane_no_open_pr` | 50.63 | — | .worktrees/long-lived |
| `branch:repair/registry-3640` | branch | `repair/registry-3640` | False | `stale_lane_no_open_pr` | 44.76 | — | .worktrees/pr-3640-registry-fix |
| `branch:slice/2711-f1` | branch | `slice/2711-f1` | True | `issue_closed_by_merged_pr` | 282.17 | — |  |
| `branch:slice/2711-f10` | branch | `slice/2711-f10` | True | `issue_closed_by_merged_pr` | 282.15 | — |  |
| `branch:slice/2711-f2` | branch | `slice/2711-f2` | True | `issue_closed_by_merged_pr` | 282.48 | — |  |
| `branch:slice/2711-f3` | branch | `slice/2711-f3` | True | `issue_closed_by_merged_pr` | 282.51 | — |  |
| `branch:slice/2711-f4` | branch | `slice/2711-f4` | True | `issue_closed_by_merged_pr` | 281.01 | — |  |
| `branch:slice/2711-f5` | branch | `slice/2711-f5` | True | `issue_closed_by_merged_pr` | 280.83 | — |  |
| `branch:slice/2711-f6` | branch | `slice/2711-f6` | True | `issue_closed_by_merged_pr` | 282.45 | — |  |
| `branch:slice/2711-f7` | branch | `slice/2711-f7` | True | `issue_closed_by_merged_pr` | 281.33 | — |  |
| `branch:slice/2711-f8` | branch | `slice/2711-f8` | True | `issue_closed_by_merged_pr` | 282.39 | — |  |
| `branch:slice/2711-f9` | branch | `slice/2711-f9` | True | `issue_closed_by_merged_pr` | 281.17 | — |  |
| `branch:slice/3723-wave2-proof-bb99` | branch | `slice/3723-wave2-proof-bb99` | True | `issue_closed_by_merged_pr` | 14.5 | 698 |  |
| `branch:slice/claude-ci-consumer/part1` | branch | `slice/claude-ci-consumer/part1` | True | `stale_lane_no_open_pr` | 254.74 | — |  |
| `branch:slice/denialfloor-mut` | branch | `slice/denialfloor-mut` | True | `stale_lane_no_open_pr` | 95.54 | — |  |
| `branch:slice/grants-version-bump/part1` | branch | `slice/grants-version-bump/part1` | True | `stale_lane_no_open_pr` | 254.95 | — |  |
| `branch:slice/recon-leftovers` | branch | `slice/recon-leftovers` | True | `stale_lane_no_open_pr` | 88.48 | — |  |
| `branch:slice/recon-t12` | branch | `slice/recon-t12` | True | `stale_lane_no_open_pr` | 88.56 | — |  |
| `branch:slice/recon-t13t15` | branch | `slice/recon-t13t15` | True | `stale_lane_no_open_pr` | 88.5 | — |  |
| `branch:slice/recon-t20` | branch | `slice/recon-t20` | True | `stale_lane_no_open_pr` | 88.54 | — |  |
| `branch:slice/recon-t6t14` | branch | `slice/recon-t6t14` | True | `stale_lane_no_open_pr` | 88.52 | — |  |
| `branch:slice/spec-v2-wave2/3133-t13` | branch | `slice/spec-v2-wave2/3133-t13` | True | `issue_closed_by_merged_pr` | 143.74 | — |  |
| `branch:slice/spec-v2-wave2/3134-t10` | branch | `slice/spec-v2-wave2/3134-t10` | True | `issue_closed_by_merged_pr` | 141.99 | — |  |
| `branch:slice/spec-v2-wave2/3136-t6-t7-t14` | branch | `slice/spec-v2-wave2/3136-t6-t7-t14` | True | `issue_closed_by_merged_pr` | 142.11 | — |  |
| `branch:slice/spec-v2-wave2/3138-t16-ingest` | branch | `slice/spec-v2-wave2/3138-t16-ingest` | True | `issue_closed_by_merged_pr` | 156.1 | — |  |
| `branch:slice/spec-v2-wave2/3138-t17-authoring` | branch | `slice/spec-v2-wave2/3138-t17-authoring` | True | `issue_closed_by_merged_pr` | 156.46 | — |  |
| `branch:slice/spec-v2-wave2/3139-t15` | branch | `slice/spec-v2-wave2/3139-t15` | True | `issue_closed_by_merged_pr` | 156.66 | — |  |
| `branch:slice/spec-v2-wave2/3140-t1-t2` | branch | `slice/spec-v2-wave2/3140-t1-t2` | True | `issue_closed_by_merged_pr` | 143.43 | — |  |
| `branch:slice/spec-v2-wave2/3141-t18` | branch | `slice/spec-v2-wave2/3141-t18` | True | `issue_closed_by_merged_pr` | 142.84 | — |  |
| `branch:slice/spec-v2-wave2/3142-t20` | branch | `slice/spec-v2-wave2/3142-t20` | True | `issue_closed_by_merged_pr` | 141.5 | — |  |
| `branch:slice/spec-v2-wave2/3143-t0-t3` | branch | `slice/spec-v2-wave2/3143-t0-t3` | True | `issue_closed_by_merged_pr` | 156.34 | — |  |
| `branch:walk-live` | branch | `walk-live` | True | `stale_lane_no_open_pr` | 240.3 | — |  |

## (e) Unmatched items needing an owner decision

| Key | Kind | Category | Project | Tranche | Blocking decisions | Candidates / question |
|---|---|---|---|---:|---|---|
| `branch:issue/1163-acceptance-reaudit` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3182-pf1-v5-page-successor` | branch | `local_worktree_unclaimed_issue` | T17 | 5 | — |  |
| `branch:issue/3350-snapshot-refresh-2026-12-25` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3736-sequencing-conformance-rules` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3766-agent-plan-round` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3767-agui-reasoning` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3769-router-judge` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3770-portfolio-truthful` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3771-media-promotion` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3772-slot-sync-replay` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3843-b023-external-uncited-classifier` | branch | `work_package_unassigned` | BLOG-PROGRAMME | 0 | — | which A3 work package of BLOG-PROGRAMME (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3844-b023-review-fixer-guard` | branch | `work_package_unassigned` | BLOG-PROGRAMME | 0 | — | which A3 work package of BLOG-PROGRAMME (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3848-wp-lineage-session-contract` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3849-issue-structure-rework` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3850-wp-anchor-issues` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3851-in-flight-pr-rework` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:issue/3852-in-flight-lineage-map` | branch | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `branch:lane/architecture-buildout` | branch | `project_unmatched` | — | — | — | which A3 project does this item belong to? |
| `branch:lane/research-capability` | branch | `project_unmatched` | — | — | — | which A3 project does this item belong to? |
| `issue:1163` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3350` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3736` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3766` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3767` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3769` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3770` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3771` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3772` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3817` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3831` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3832` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3834` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3835` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3840` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3842` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3843` | issue | `work_package_unassigned` | BLOG-PROGRAMME | 0 | — | which A3 work package of BLOG-PROGRAMME (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3844` | issue | `work_package_unassigned` | BLOG-PROGRAMME | 0 | — | which A3 work package of BLOG-PROGRAMME (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3848` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3849` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3850` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3851` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `issue:3852` | issue | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `pr:3822` | pr | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `pr:3824` | pr | `multi_project_batch` | — | — | — | this PR closes issues across several projects — split into one work-package PR per project or record the batch as one w… |
| `pr:3837` | pr | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `pr:3841` | pr | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `pr:3845` | pr | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `pr:3846` | pr | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |
| `pr:3847` | pr | `work_package_unassigned` | T0 | 0 | — | which A3 work package of T0 (tranche 0) does this deliver, or is a new work package recorded? |

## In-flight PRs

| PR | Branch | Project | Tranche | WP | Disposition | Compliance | Gaps |
|---:|---|---|---:|---|---|---|---|
| #3822 | `issue/3817-live-refresh-2026-12-26` | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3824 | `issue/3723-wave2-acceptance-truth` | — | — | — | `needs_owner` | `grandfathered` | legacy_branch_name, multi_project_batch, no_wp_label, pr_closes_already_closed_issue, pr_closes_issue_closed_by_merged_pr, work_package_unassigned |
| #3837 | `issue/3832-work-package-ci-budget` | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3841 | `issue/3835-work-package-lineage-record` | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3845 | `issue/3840-u2-post-reset-ledgers` | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3846 | `issue/3842-live-registry-pagination-budget` | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3847 | `issue/3834-work-package-lineage` | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #4144 | `automation/issue-registry-20261227T055936Z` | — | — | — | `non_programme` | `compliant` |  |

## Issues in scope

| Issue | State | Project | Tranche | WP | Disposition | Compliance | Gaps |
|---:|---|---|---:|---|---|---|---|
| #1163 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #2997 | claimed | T0 | 0 | — | `superseded` | `grandfathered` | claimed_without_branch, no_wp_label, stale_claim_without_branch, work_package_unassigned |
| #3067 | claimed | T17 | 5 | — | `superseded` | `grandfathered` | claimed_without_branch, milestone_mismatch, no_wp_label, programme_tranche_mismatch, stale_claim_without_branch, work_package_unassigned |
| #3069 | claimed | T0 | 0 | — | `superseded` | `grandfathered` | claimed_without_branch, no_wp_label, stale_claim_without_branch, work_package_unassigned |
| #3350 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3736 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3766 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned |
| #3767 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned |
| #3769 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned |
| #3770 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned |
| #3771 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned |
| #3772 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, missing_milestone, no_wp_label, work_package_unassigned |
| #3817 | needs-human | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3831 | claimed | T0 | 0 | — | `task_issue` | `grandfathered` | issue_not_ready, no_wp_label, work_package_unassigned |
| #3832 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3834 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3835 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3840 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3842 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3843 | claimed | BLOG-PROGRAMME | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, milestone_mismatch, no_wp_label, programme_tranche_mismatch, work_package_unassigned |
| #3844 | claimed | BLOG-PROGRAMME | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, milestone_mismatch, no_wp_label, programme_tranche_mismatch, project_labels_conflict, work_package_unassigned |
| #3848 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3849 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3850 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | legacy_branch_name, no_wp_label, work_package_unassigned |
| #3851 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |
| #3852 | claimed | T0 | 0 | — | `in_flight_wp_pr` | `grandfathered` | issue_not_ready, legacy_branch_name, no_wp_label, work_package_unassigned |

## Active branches (not superseded / not non-programme)

| Branch | Issue | Project | Tranche | WP | Disposition | Remote | In window | Worktree | Gaps |
|---|---:|---|---:|---|---|---:|---:|---|---|
| `issue/1163-acceptance-reaudit` | 1163 | T0 | 0 | — | `in_flight_wp_pr` | True | False | .worktrees/issue-1163 | legacy_branch_name, work_package_unassigned |
| `issue/3182-pf1-v5-page-successor` | 3182 | T17 | 5 | — | `needs_owner` | False | False | .worktrees/architecture-build… | legacy_branch_name, local_only_branch, work_package_unassigned |
| `issue/3350-snapshot-refresh-2026-12-25` | 3350 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3350 | legacy_branch_name, work_package_unassigned |
| `issue/3736-sequencing-conformance-rules` | 3736 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3736 | legacy_branch_name, work_package_unassigned |
| `issue/3766-agent-plan-round` | 3766 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3766 | legacy_branch_name, work_package_unassigned |
| `issue/3767-agui-reasoning` | 3767 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3767 | legacy_branch_name, work_package_unassigned |
| `issue/3769-router-judge` | 3769 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3769 | legacy_branch_name, work_package_unassigned |
| `issue/3770-portfolio-truthful` | 3770 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3770 | legacy_branch_name, work_package_unassigned |
| `issue/3771-media-promotion` | 3771 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3771 | legacy_branch_name, work_package_unassigned |
| `issue/3772-slot-sync-replay` | 3772 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3772 | legacy_branch_name, work_package_unassigned |
| `issue/3843-b023-external-uncited-classifier` | 3843 | BLOG-PROGRAMME | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3843 | legacy_branch_name, work_package_unassigned |
| `issue/3844-b023-review-fixer-guard` | 3844 | BLOG-PROGRAMME | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3844 | legacy_branch_name, work_package_unassigned |
| `issue/3848-wp-lineage-session-contract` | 3848 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3848 | legacy_branch_name, work_package_unassigned |
| `issue/3849-issue-structure-rework` | 3849 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3849 | legacy_branch_name, work_package_unassigned |
| `issue/3850-wp-anchor-issues` | 3850 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3850 | legacy_branch_name, work_package_unassigned |
| `issue/3851-in-flight-pr-rework` | 3851 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3851 | legacy_branch_name, work_package_unassigned |
| `issue/3852-in-flight-lineage-map` | 3852 | T0 | 0 | — | `in_flight_wp_pr` | True | True | .worktrees/issue-3852 | legacy_branch_name, work_package_unassigned |
| `lane/architecture-buildout` | — | — | — | — | `needs_owner` | True | True |  | branch_no_linked_issue, legacy_branch_name, work_package_unassigned |
| `lane/research-capability` | — | — | — | — | `needs_owner` | True | True | .worktrees/research-capability | branch_no_linked_issue, legacy_branch_name, work_package_unassigned |

## A3 work-package coverage by project

| Project | Tranche | WPs | Anchored | In-flight items assigned |
|---|---:|---:|---:|---:|
| 2013-THE-RESEARCHER-TOOL-SCHEMAS | 0 | 2 | 0 | 0 |
| ARCH-BIZ | 0 | 2 | 2 | 0 |
| ARCH-DATA | 0 | 5 | 5 | 0 |
| ARCH-MODEL | 0 | 3 | 3 | 0 |
| ARCH-PRELIM | 0 | 2 | 2 | 0 |
| ARCH-PRINCIPLES | 0 | 3 | 3 | 0 |
| BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING | 0 | 2 | 0 | 0 |
| BLOG-PROGRAMME | 0 | 4 | 4 | 0 |
| CODING-DRILL | 0 | 3 | 3 | 0 |
| CONTENT | 0 | 3 | 3 | 0 |
| DESIGN-PUBLISH | 0 | 2 | 2 | 0 |
| GEMBA-WALK | 0 | 4 | 4 | 0 |
| M0 | 0 | 3 | 3 | 0 |
| P0 | 0 | 3 | 3 | 0 |
| PLATFORM | 0 | 3 | 3 | 0 |
| REMED | 0 | 11 | 0 | 0 |
| S00 | 0 | 3 | 3 | 0 |
| S01 | 0 | 4 | 4 | 0 |
| SPEC-V2 | 0 | 3 | 3 | 0 |
| T0 | 0 | 4 | 4 | 0 |
| WEBSITE-PROSPECTS | 0 | 2 | 2 | 0 |
| M1 | 1 | 2 | 2 | 0 |
| M2 | 1 | 2 | 2 | 0 |
| M5T | 1 | 3 | 3 | 0 |
| M5V | 1 | 3 | 3 | 0 |
| S02 | 1 | 3 | 3 | 0 |
| T1 | 1 | 6 | 6 | 0 |
| T11 | 1 | 10 | 10 | 0 |
| C1 | 2 | 4 | 4 | 0 |
| M3 | 2 | 3 | 3 | 0 |
| M4 | 2 | 2 | 2 | 0 |
| M5A | 2 | 3 | 3 | 0 |
| M5B | 2 | 2 | 2 | 0 |
| M5C | 2 | 2 | 2 | 0 |
| S03 | 2 | 5 | 5 | 0 |
| T2 | 2 | 4 | 4 | 0 |
| M6 | 3 | 2 | 2 | 0 |
| M7 | 3 | 3 | 3 | 0 |
| M8 | 3 | 3 | 3 | 0 |
| S04 | 3 | 4 | 4 | 0 |
| T13 | 3 | 4 | 4 | 0 |
| T3 | 3 | 3 | 3 | 0 |
| A1 | 4 | 5 | 5 | 0 |
| OPENPLANNER-V2-DEMO-PACKAGE-ASSE | 4 | 4 | 0 | 0 |
| S05 | 4 | 4 | 4 | 0 |
| S07 | 4 | 2 | 2 | 0 |
| S09 | 4 | 3 | 3 | 0 |
| T10 | 4 | 6 | 6 | 0 |
| T14 | 4 | 3 | 3 | 0 |
| T16 | 4 | 4 | 4 | 0 |
| T18 | 4 | 4 | 4 | 0 |
| T19 | 4 | 2 | 2 | 0 |
| T4 | 4 | 4 | 4 | 0 |
| T9 | 4 | 10 | 10 | 0 |
| C2 | 5 | 7 | 7 | 0 |
| S06 | 5 | 4 | 4 | 0 |
| S08 | 5 | 2 | 2 | 0 |
| S17 | 5 | 4 | 4 | 0 |
| T17 | 5 | 3 | 3 | 0 |
| T20 | 5 | 5 | 5 | 0 |
| T7 | 5 | 3 | 3 | 0 |
| ASSET | 6 | 3 | 3 | 0 |
| S06a | 6 | 5 | 0 | 0 |
| S06b | 6 | 5 | 5 | 0 |
| S10 | 6 | 5 | 5 | 0 |
| S11 | 6 | 3 | 3 | 0 |
| T19F | 6 | 4 | 4 | 0 |
| W1 | 6 | 2 | 2 | 0 |
| RESEARCH | 7 | 2 | 0 | 0 |
| S06c | 7 | 5 | 5 | 0 |
| S15 | 7 | 2 | 2 | 0 |
| S16 | 7 | 4 | 4 | 0 |
| PROCESS-FLOW-PROBE-2026-12-24 | 8 | 4 | 0 | 0 |
| S06d | 8 | 5 | 5 | 0 |
| S13 | 8 | 4 | 4 | 0 |
| S19 | 8 | 4 | 4 | 0 |
| PROMPT-PARTS | 9 | 4 | 0 | 0 |
| S18 | 9 | 4 | 4 | 0 |
| S20 | 9 | 4 | 4 | 0 |
| S21 | 9 | 7 | 7 | 0 |
| S12 | 10 | 4 | 4 | 0 |
| T5 | 10 | 4 | 4 | 0 |
| S14 | 11 | 3 | 3 | 0 |
| T6 | 11 | 5 | 5 | 0 |
| T8 | 11 | 2 | 2 | 0 |
| T15 | 12 | 3 | 3 | 0 |
| T12 | 13 | 3 | 3 | 0 |

## Pending owner decisions (A3)

| Decision | Status | Topic | Blocks projects | Blocks WPs |
|---|---|---|---|---:|
| OD-01 | decided | GEMBA-WALK | GEMBA-WALK | 2 |
| OD-14 | decided | M2 | M2, M3, M4, M5A, M5B, M5C, M6, M7, M8, W1 | 20 |
| OD-22 | decided | M6 | M6 | 2 |
| OD-27 | decided | ARCH-* placement | ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES | 10 |
| OD-33 | decided | SAFe 6.0 conformance | T10 | 2 |
| OD-34 | decided | research capability | — | 0 |
| OD-35 | decided | Strategy contract | M8 | 2 |
| OD-36 | decided | HR staffing contract | — | 0 |
| OD-37 | decided | conversation surface | — | 0 |
| OD-38 | decided | prompt-parts loop | — | 0 |
| OD-39 | decided | marketing/GTM core | — | 0 |
| OD-40 | decided | architecture companion items | — | 0 |
| OD-41 | decided | conveyor replaces fr/n8n/kanban/w2v | — | 0 |
| OD-42 | decided | MinIO retirement | — | 0 |
| OD-43 | decided | tenant-only licences | T11 | 2 |
| OD-44 | decided | MCP grant surface | A1 | 2 |
| DEC-M3-DEFERRAL | decided | M3 deferral | M3, M6, M7 | 6 |
| DEC-M7 | decided | M7 | M7 | 2 |
| DEC-W1 | decided | W1 | W1 | 2 |
| DEC-ASSET | decided | ASSET | ASSET | 2 |
| DEC-ORPHAN-WBS | decided | orphan WBS project | — | 9 |
| DEC-PROBES | decided | probes | — | 0 |
| ADR-0043-1 | decided | GitHub Project topology | — | 0 |
| ADR-0043-2 | decided | anchor issue | — | 0 |
| ADR-0043-3 | decided | branch convention | — | 0 |
| ADR-0043-4 | decided | GitHub Projects v2 write route | — | 0 |
| ADR-0043-5 | decided | merge-queue ruleset and ADR adoption | — | 0 |
| OD-49 | decided | REMED project admission | — | 0 |
| OD-50 | decided | 2013 The Researcher project registration | — | 0 |

## Reproduce

```bash
python3 scripts/ci/in_flight_map.py --plan docs/plans/architecture/a3-remediation-plan.json \
  --snapshot docs/evidence/lineage/in-flight-snapshot-2026-12-27.json \
  --out docs/evidence/lineage/in-flight-map-2026-12-27.json --md docs/evidence/lineage/in-flight-map-2026-12-27.md
python3 scripts/ci/in_flight_map.py --plan docs/plans/architecture/a3-remediation-plan.json \
  --snapshot docs/evidence/lineage/in-flight-snapshot-2026-12-27.json --check docs/evidence/lineage/in-flight-map-2026-12-27.json --md docs/evidence/lineage/in-flight-map-2026-12-27.md
```
