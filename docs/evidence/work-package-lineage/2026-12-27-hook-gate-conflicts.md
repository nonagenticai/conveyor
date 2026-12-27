# Work-package PR lineage — hook and gate conflicts recorded 2026-12-27

Owner direction 2026-12-27 (ADR 0043, `docs/decisions/0043-work-package-pr-lineage.md`): a work
package is ONE PR — anchor issue (`work-package` + `wp:<uuid>`), branch
`wp/<project-key>-<wp8>-<slug>`, tasks as commits or nested `task` issues. The pure resolver and
target rules are `scripts/ci/work_package_lineage.py` (`WP_BRANCH_RE`, `parse_branch`,
`lineage_verdict`, `multiplicity_gaps`, `duplicate_work_package_pr`, `task_pr_forbidden`).

Measured at `origin/main@9110dab301` (2026-12-27). **This unit edits none of the files below**
(guarded hooks and scripts owned by other lanes); the gate-wiring lane (#3834) and the CI-budget
lane (#3832) own the changes. Until they land, a new work-package anchor lane opens its one PR
from the transitional `issue/<anchor>-<slug>` branch with `wp:<uuid>` on the anchor.

## A. Repo hooks — `.claude/hooks/` (guarded; owner applies / gate-wiring lane)

| File | Current requirement (measured) | Conflict with `wp/**` + `work-package`/`task` | Change the gate-wiring lane must make |
|---|---|---|---|
| `.claude/hooks/block-unissued-pr.py` | `HEAD_RE = re.compile(r"^issue/[0-9]+-.+")` (line 53); `gh pr create` denied unless the head matches an `issue/<n>-<slug>` branch, the body carries `Closes #<n>` and the four delivery headings; claim-commit rule requires every `claim: conveyor#<m>` to be in the body's `Closes` set | Every `wp/<project-key>-<wp8>-<slug>` head is denied (`PR denied: head ... must be issue/<n>-<slug>`); a work-package PR may close an anchor plus many task issues, and a task PR must be refused (`task_pr_forbidden`) and a second WP PR refused (`duplicate_work_package_pr`) | Accept `wp/...` heads matching `work_package_lineage.WP_BRANCH_RE` (and the transitional `issue/<anchor>-<slug>` with a `wp:<uuid>` anchor); keep `Closes` allowing anchor + task lines; call `work_package_lineage.lineage_verdict` for task-PR / duplicate-WP refusal; update `.claude/hooks/tests/test-guards.py` and `test-foreign-claim.py` fixtures |
| `.claude/hooks/block-unready-claim.py` | `BRANCH_PREFIX = "issue/"` (line 53), `ISSUE_REF_RE = re.compile(r"^issue/(\d+)(?:-|$)")` (line 54); branch creation `issue/<n>-*` runs `board.py --contract N` | A `wp/...` branch matches neither pattern: the DoR/sequencing gate is silently skipped for new work; there is no work-package readiness lookup (anchor `wp:<uuid>`, active-tranche baseline, `needs`) | Parse `wp/<project-key>-<wp8>-<slug>` via `work_package_lineage.parse_branch`, resolve the WBS `work_package` node and its anchor issue, run the work-package readiness/sequencing verdict (and keep the legacy `issue/<n>-*` path) |
| `.claude/hooks/block-over-cap-lane.py` | `BRANCH_PREFIX = "issue/"` (line 44); branch-creating commands naming `issue/*` are checked against the WIP cap from `wip.py` | `wp/...` branch creation bypasses the cap; the cap count (`wip.py:OPEN_PR_HEAD`, `board.py:LANE_REF_RE`) counts only `issue/` heads/PRs | Detect `wp/...` branch creation, count one lane per work package (`wp/<project-key>-<wp8>-<slug>` branch or open PR) and apply the cap at the work-package claim, not per task |
| `.claude/hooks/block-shared-root-commit.py` | Denies `git commit` in the shared root; allow message names `.worktrees/issue-<n>` | None (any worktree is allowed); the guidance text names only `.worktrees/issue-<n>` | Add `.worktrees/wp-<wp8>` to the guidance string (cosmetic) |
| `.claude/hooks/block-unmerged-close.py` | Protects a `unit` issue from closing without a MERGED closing PR | Does not cover `work-package` anchors or `task` issues that will close via the work-package PR (`Closes #<anchor>`, `Closes #<task>`) | Extend the label scope to `work-package` and `task`; require the merged work-package PR that carries `Closes #<n>` (one PR per work package) |
| `.claude/hooks/block-ungated-pr.py`, `block-pr-flags.py`, `block-unsigned-commit.py`, `block-unfinished-push.py`, `block-session-thrash.py` | Worktree gate stamp / PR flags / DCO / push subjects / thrash guard | None — no branch-shape assumption (the gate stamp is per worktree) | No branch-pattern change; the gate stamp must be written in the `wp` worktree (`gate-affected.sh` unchanged) |

## B. Workflow triggers — `.github/workflows/`

| File | Current requirement (measured) | Conflict with `wp/**` | Change |
|---|---|---|---|
| `.github/workflows/preflight.yml` | `on.push.branches: ['issue/**', 'lane/**', 'slice/**']` (line 28) | A push to `wp/...` runs no preflight; the free compile/lint loop is missing for work-package branches | Add `'wp/**'` to the push branches (the CI-budget lane #3832 owns the workflow) |
| `.github/workflows/proof.yml` | `on.push.branches: ['issue/**', 'lane/**', 'slice/**']` (line 21) | `wp/**` pushes do not run the proof workflow | Add `'wp/**'` when the proof trigger is updated (owner of `proof.yml` — confirm; not changed here) |
| `.github/workflows/bevy.yml` | `on.push.branches: ['issue/**', 'bevy/**']` (line 30) | `wp/**` pushes do not run bevy; only relevant to bevy work packages | Add `'wp/**'` only if a bevy work package is opened |
| `.github/workflows/ci-public.yml` | `merge_group` + `pull_request` suite; `pr-contract` job runs `scripts/ci/pr_contract.py`; `classify`/budget | `pr-contract` compares one PR body to one linked issue (first `Closes #N`) and has no work-package PR contract, no `duplicate_work_package_pr` / `task_pr_forbidden` check; the CI budget text is per issue (owned by #3832) | Wire `work_package_lineage.lineage_verdict`/`multiplicity_gaps` into `pr-contract`; one `ci-public` PR run + one `merge_group` + one fix run per work-package PR (#3832) |
| `.github/workflows/issue-integrity.yml`, `board.yml` | React to issue `opened`/`edited`/`closed`/`create` events; `issue_integrity.py` gates `unit` issues | No `work-package` anchor or `task` label handling; the `work-package`/`task` labels do not exist in the repo label set yet (measured with `gh label list` 2026-12-27) | Create the `work-package` and `task` labels; extend `issue_integrity.py` hierarchy/closure to anchors (`wp:<uuid>`, anchor project/tranche) and light `task` issues (no full DoR) |

## C. Scripts enforcing `issue/<n>-*` (owned by #3834 / #3832 / siblings — not edited here)

| File | Current requirement (measured) | Conflict with `wp/**` | Change required |
|---|---|---|---|
| `scripts/ci/board.py` | `LANE_REF_RE = re.compile(r"^issue/(\d+)(?:-|$)")` (line 231); `branches_for`, `branch_for`, `lane_issue`, `pr_contract_issue_gaps`, `readiness_verdict`, `branch_claim` resolve only `issue/<n>` refs | A `wp/...` branch/PR is invisible to the lane map, claim check and `--branch-claim`; work-package readiness/sequencing is not evaluated from the `wp:` label/branch | Resolve `wp/<project-key>-<wp8>-<slug>` to its WBS work package and anchor; apply sequencing/readiness at the WP level (G1 in `docs/plans/work-package-pr-lineage.md` §4) |
| `scripts/ci/wip.py` | `OPEN_PR_HEAD = re.compile(r"^issue/(?P<n>[0-9]+)(?:-|$)")` (line 50); a lane is an `issue/<n>-*` branch or open PR | Work-package lanes are not counted in the WIP cap | Count `wp/...` heads/PRs, one per work package |
| `scripts/ci/control_snapshot.py` | `ISSUE_REF = ^refs/heads/issue/(?P<n>[0-9]+)-` (line 64), `LANE_HEAD_REF = ^issue/(?P<n>[0-9]+)(?:-|$)` (line 65) | Work-package branches/PRs are invisible in the control snapshot | Add `wp/...` parsing to the snapshot claim map |
| `scripts/ci/queue_alarm.py` | `ISSUE_BRANCH = re.compile(r"^issue/(\d+)-")` (line 64); line 670 refuses a head that is "not an issue/<n>-* branch" | A red `merge_group` group containing a `wp/...` PR cannot be attributed or labelled `queue-red` | Accept `wp/...` heads (resolve `wp8` to the work-package anchor) instead of requiring `issue/<n>-*` |
| `scripts/ci/queue_heal.py` | `ISSUE_BRANCH = queue_alarm.ISSUE_BRANCH` (line 60); line 201 refuses a non-`issue/<n>-*` head | Queue heal never pushes a heal commit to a `wp/...` branch | Accept `wp/...` heads with the same open/same-repo/verified guards |
| `scripts/ci/served-spec-lock.py` | `ISSUE_BRANCH = re.compile(r"^issue/(\d+)-")` (line 122); lines 398/467 refuse a non-`issue/<n>-*` head | A stale `served-spec.lock.json` on a `wp/...` branch cannot be regenerated by the heal path | Accept `wp/...` heads (wp8 → work package) for lock healing |
| `scripts/ci/issue_contract.py` | `contract_gaps` requires the full unit DoR/story/Gherkin/INVEST/DoD on a `unit` issue; sequencing binds through `wp:<uuid>` labels; `Package:` guard | A light `task` issue (`task` + `wp:<uuid>`) would be refused the full unit contract; a `work-package` anchor is not bound/required to `wp:<uuid>` as the anchor | Skip the full DoR for `task` issues, require `wp:<uuid>` on `work-package` anchors, keep lenient/forward-only for pre-2026-12-27 issues (G7) |
| `scripts/ci/pr_contract.py` | `linked_issue(pr_body)` returns one issue (first `Closes #N`), compares the PR body to that issue's body; no WP multiplicity check | A work-package PR closes an anchor plus N task issues; a task-owned PR and a second PR for the same `wp:<uuid>` are not refused; the PR body is judged against the anchor issue body instead of the work-package contract | Resolve the work-package identity from the branch/label, accept `Closes #<anchor>` + `Closes #<task>`, refuse `task_pr_forbidden` and `duplicate_work_package_pr` via `work_package_lineage.lineage_verdict`/`multiplicity_gaps`, grandfather pre-2026-12-27 PRs (G2) |
| `scripts/ci/issue_integrity.py` | Closure/hierarchy gate for issues labelled `unit` only; `wp:<uuid>` checked only when a `unit` issue carries it and the project has work packages | `work-package` anchors and `task` issues are outside the closure/hierarchy gate; a task-owned PR is not refused | Extend to `work-package` and `task` labels; anchor closes via its merged work-package PR; task closes via `Closes #<task>` (G6) |
| `scripts/ci/early-gate.sh` | Offline fixture list (no `work_package_lineage.sh` entry yet) | The lineage harness is not run by the early gate | Wire `scripts/ci/tests/work_package_lineage.sh` into the early gate (owned by #3834 P6) |
| `scripts/ci/gate-affected.sh` | No `issue/` branch assumption; statics run `check-skills.py` on `.claude/skills` changes | None (compatible with `wp/**` worktrees) | No change |

## D. Host hook (outside the repository)

- `~/.claude/hooks/claim-before-branch.py` — `UNIT_ID` regex
  `(?:^|[/_-])(?P<kind>[a-z]{2,6})[/_-]?(?P<num>\d{2,6}(?:-\d{1,6})*)(?:$|[/_-])` does not parse
  `wp/<project-key>-<wp8>-<slug>` as a unit id (no numeric id for the `wp` token), so the hook
  falls back to its shared-distinctive-word collision check. It does not refuse the name; the
  owner should add a `wp/<project-key>-<wp8>` unit-id form if work-package branches start
  colliding on words.

## E. Tests that pin the legacy wording (kept green by this unit)

- `scripts/ci/tests/delivery_protocol.sh` (`PROTO.1` requires "Work is claimed by a GitHub issue"
  in `CLAUDE.md` and `## Issue content contract` in `03-DELIVERY.md`).
- `scripts/ci/tests/delivery_record.sh` (`P2.1`, `P3.1` require "contract baseline, 2026-11-28",
  "no second baseline", "One rule covers both.", "one lane and exactly one PR", "absorbed",
  "never gets its own branch or PR", "one plan = one issue" in `03-DELIVERY.md`).
- `scripts/ci/tests/delivery_skills.sh` (`SC.1`–`SC.3` pin the skill/contract lines).
- `.claude/hooks/tests/test-foreign-claim.py` (`foreignclaim.6` pins `block-unissued-pr.py` in
  `CLAUDE.md`; `foreignclaim.7` pins the foreign-claim catalogue anchor in `conveyor-refusals`).
