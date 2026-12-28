# conveyor — session entry contract

Read, in order: `docs/SPEC.md` → `docs/plans/00-INDEX.md` → `docs/plans/03-DELIVERY.md` → the
`S##` slice plan you are building.

**Work is claimed by a GitHub issue, never by conversation or by a branch you create first.**

**Project PR lineage — owner direction 2026-12-28 (supersedes ADR 0043's work-package PR rule).**
New work is a **project = one PR** — one project is delivered by exactly one non-draft PR; its
work packages are commits (or nested issues) inside that PR, never their own PR. Read
`docs/decisions/0043-work-package-pr-lineage.md`, `docs/plans/work-package-pr-lineage.md` and
`scripts/ci/work_package_lineage.py` for the lineage record:

- **Hierarchy (ADR 0044).** `main` ← `tranche/<n>-<slug>` ← `project/<KEY>` ←
  `wp/<project-key>-<wp8>-<slug>` ← task commits. A work package branch merges into
  `project/<KEY>` (fetch, merge, push — no PR of its own); the project's one PR is
  `project/<KEY>` → `tranche/<n>-<slug>` and carries `Rolls-up: project <KEY>`; a
  `tranche/<n>-<slug>` roll-up targets `main` and carries `Rolls-up: tranche <n>`. A wrong base
  is refused `wrong_base`, a missing marker `rollup_marker_missing`, a task branch
  `task_branch_forbidden`. `gh pr merge --squash` is allowed only when the PR base is not `main`.
  Creating a `project/...`/`tranche/...` branch is a roll-up action, not a unit claim, and is
  excluded from the WIP lane count.
- **One PR per project.** The delivery unit is the project: one non-draft PR (`project/<KEY>` →
  `tranche/<n>-<slug>`) carries all of its work packages as commits (one per task/slice/defect).
  A work package no longer gets its own PR; a second PR for the same project — or a PR naming a
  `wp:<uuid>` work package whose project already has its PR — is refused
  `duplicate_work_package_pr`; add the commits to the project's one PR or resume it.
- The **anchor issue** carries the `work-package` label and the `wp:<uuid>` label (claim,
  discussion, task nesting); the project PR closes it with `Closes #<anchor>`. A **task** issue
  (`task` + `wp:<uuid>`) nests under the anchor (native sub-issue) or lands as a commit in the
  project PR (or on the work-package branch `wp/<project-key>-<wp8>-<slug>` under ADR 0043); it
  never gets its own branch or PR (`task_pr_forbidden`), and the same PR body carries
  `Closes #<task>`.
- The **claim check** is
  `python3 scripts/ci/work_package_claim.py --repo nonagenticai/conveyor --ref <branch>` (exit 0
  ready): `block-unready-claim.py` runs that verdict on the branch creation,
  `block-over-cap-lane.py` counts the branch as a lane, `board.yml` runs `board.py --branch-claim`
  on the create event, and `block-unissued-pr.py` accepts the `wp/...` head when the body closes
  its anchor and refuses a task-owned PR.
- A project is a GitHub Project board projected from the record (observable, never closure or
  status authority).
- The CI budget is **one `ci-public` PR run + one `merge_group` run + at most one fix run per
  project PR** after a red. Task commits are pushed before the PR opens (branch pushes run
  only the free `preflight.yml` compile/lint loop); the PR opens once when
  `bash scripts/ci/gate-affected.sh` is green. No draft PRs, no push/draft to probe CI.
- **Legacy exemption (forward-only).** Lanes in flight before 2026-12-27T00:00:00Z — an existing
  `issue/<n>-<slug>` branch or PR, a batch head — keep the legacy protocol: one unit issue = one
  branch `issue/<n>-<slug>` = **exactly one PR** (`Closes #<n>`), slices as commits on that
  branch. They are never re-branched or re-PR'd for the new model. A **transitional**
  `issue/<anchor>-<slug>` branch whose anchor carries `wp:<uuid>` on the same project is accepted
  until the anchor migrates. The `wp/**` hooks are wired by this lane (the hooks accept `wp/`
  branches and PRs); the PR contract is #3834/#3847 and the `wp/**` `preflight.yml` trigger is
  the CI-budget lane (#3832/#3837) — until it lands, push the `wp/` branch and
  `gh workflow run preflight.yml --ref <branch>` for the compile loop.
- Before `git checkout -b` / `git switch -c` / `git worktree add -b`, run the `issue-pickup`
  skill or perform its checks. No issue → no branch → no work.
- An issue body follows `03-DELIVERY.md`'s **issue content contract**: Definition of Ready, BDD
  acceptance per part, typed dependencies, Definition of Done. `issue-pickup` refuses an unready
  issue; `issue-deliver` refuses to merge before the DoD.
- Work in a worktree — `.worktrees/issue-<n>` (legacy) or `.worktrees/wp-<wp8>`; never commit in
  this shared root checkout.
- Install the checked-in git hooks once per clone: `bash scripts/install-hooks.sh` sets
  `core.hooksPath=.githooks`. `.githooks/pre-commit` runs `scripts/ci/early-gate.sh` (offline
  static checks that take several seconds; the wall time varies with machine load — shell/Python
  syntax, actionlint when installed, the merge_proven, commit_msg_signoff and board fixtures),
  `.githooks/commit-msg` enforces the `Signed-off-by:` trailer, and `.githooks/pre-push` chains
  the shared pre-push hook. A push to `issue/**`,
  `lane/**` or `slice/**` automatically runs `preflight.yml` — the free compile/lint loop (no
  required status; `wp/**` is the target trigger and lands with the CI-budget lane #3832/#3837); the PR
  suite (`ci-public.yml`) runs on `pull_request`, `merge_group` and `push: main` only.
- The repo-level `PreToolUse` guards are registered in `.claude/settings.json` (ten):
  `block-shared-root-commit.py` (no `git commit` in the shared root), `block-unissued-pr.py`
  (hierarchy targets: `issue/<n>-*`→`main`, `wp/<project-key>-<wp8>-<slug>`→`project/<KEY>`,
  `project/<KEY>`→`tranche/...` with `Rolls-up: project <KEY>`, `tranche/...`→`main` with
  `Rolls-up: tranche <n>`; refuses wrong bases, `task/...`, a claim commit for an issue the body
  does not close and a task-owned PR; a `wp/` head must close its work-package anchor
  (`work-package` + `wp:<uuid>`)),
  `block-over-cap-lane.py` (WIP cap fifty over `issue/*` and `wp/*` lanes, `WIP_OVERRIDE`;
  roll-up branches excluded),
  `block-unready-claim.py` (DoR gate for a unit and the work-package claim check for a `wp/`
  branch, `DOR_OVERRIDE`; roll-up branches admitted by the record),
  `block-unsigned-commit.py` (no unsigned commit; DCO is step `id: dco` in `policy`, required
  through `checks`), `block-unfinished-push.py` (no `wip`/`fixup!`/unmerged index push,
  `PUSH_OVERRIDE`), `block-session-thrash.py` (no poll loops/filler sleeps/8th repeat,
  `THRASH_OVERRIDE`), `block-ungated-pr.py` (no PR without a `gate-affected.sh` stamp at HEAD,
  `GATE_OVERRIDE` audited), `block-pr-flags.py` (denies `gh pr create --draft` and
  `gh pr merge --squash` on `main` and `--delete-branch` anywhere; allows `--squash` when the PR
  base is not `main`; allows `gh pr merge <n> --auto`), and
  `block-unmerged-close.py` (no closing a `unit` issue without a MERGED linked PR,
  `CLOSE_OVERRIDE` audited). They fail open on an unparseable command; the text above is
  authoritative.
- Stopping before merge? Write the `<!-- handoff -->` comment from `03-DELIVERY.md`. Never end
  on a verbal status.

## Where to see the programme

- **Board:** `conveyor programme` — https://github.com/orgs/nonagenticai/projects/2 (private,
  GitHub Projects v2, org `nonagenticai`). It is a derived view of the A3 re-derived plan
  (`docs/plans/architecture/a3-remediation-plan.json`), the programme record and the GitHub
  issue/PR facts, synced by `.github/workflows/project-board.yml` → `scripts/ci/project_board.py`;
  the field layout and the `State` derivation are `docs/plans/project-board-layout.md` §2–§4.
- **`State`:** `Ready` = no `needs` prerequisite work package is not accepted and there is no
  delivery PR; `Blocked` = a `needs` prerequisite is not accepted (or the delivery PR is merged
  and the node is not yet accepted); `In delivery` = the delivery PR is open; `Accepted` /
  `Cancelled` = the WBS node's status. Over the A3 plan with no PRs the board shows 56 `Ready`
  (the tranche-0 work packages with no `needs` edge) and 238 `Blocked`.
- **Ready is a graph fact, not an authorisation.** Tranche 0 is `planned`, no accepted scope
  baseline holds an A3 work package, and the work-package claim path is not in force yet
  (ADR 0043 lineage PRs open). The board is a derived view, never closure authority; a field
  edit never writes programme state.
- **Progress record:** `docs/plans/PROGRAMME-PROGRESS.md`, generated by
  `scripts/build-programme-progress.py` from the installed design-pack snapshot.

## Refusals you will hit

A hook refused you — that is the control working. The full catalog with the exact strings is the
`conveyor-refusals` skill; the short version:

| Refusal | Sanctioned route |
|---|---|
| `BLOCKED: bare \`cargo test\` compiles locally` | no local Rust compile: `preflight.yml` is the compile/lint verdict (automatic on a branch push to `issue/**`/`lane/**`/`slice/**`, or `gh workflow run preflight.yml --ref <branch>`); `~/.claude/scripts/cargo-guard.py` is interactive-only on m4, never a gate |
| `FAIL: shell syntax` / `FAIL: python syntax` / `FAIL: fixture …` from `.githooks/pre-commit` | the early-gate pre-commit refusal: fix the named check, verify with `bash scripts/ci/early-gate.sh`, retry the same commit; never `--no-verify` |
| push rejected because the branch is in the merge queue | dequeue (`dequeuePullRequest`), push the fix, re-enqueue with `gh pr merge <n> --auto`; load `queue-operations` |
| `PR denied: … --draft` or `PR merge denied: … --squash` (on `main`) / `--delete-branch` | open non-draft; on `main` enqueue with `gh pr merge <n> --auto` (no `--squash`, no `--delete-branch`); a roll-up below `main` may squash; delete the branch separately after `MERGED` |
| `Refused: … threw the exit code away` | keep the status: `set -o pipefail` / `PIPESTATUS`; report the exit you measured |
| `Blocked: sleep N followed by: …` | `Monitor` with an until-loop, or `run_in_background: true` |
| `#NNNN was MERGED … covers this work` | `gh pr view NNNN`; same unit → report where it is, different → `FLEET_CLAIM_OVERRIDE="why"` |
| `\`issue/…\` is already pushed … claims this work` | resume on that branch; never force-push or fork a parallel one |
| `duplicate_work_package_pr` (work-package lineage contract) | one PR per project (owner direction 2026-12-28): a second PR for the same project, or naming the same `wp:<uuid>`, is refused by `scripts/ci/work_package_lineage.py:lineage_verdict` — add the commits to the project's one PR or resume it |
| `task_pr_forbidden` (work-package lineage contract) | a task issue (`task` + `wp:<uuid>`) never owns a branch or PR — land it as a commit or nested sub-issue in the project's PR |
| `403 human_only_gate` | global skill `conveyor-gate-approval` (approver ≠ requester) |
| `Refused: a shell loop that sleeps on gh` / `Refused: this waits on nothing` / `… its N time` | `Monitor` with an until-condition, `run_in_background: true`, or one bounded check; a justified repeat states `THRASH_OVERRIDE="why"` |
| `GATE BUSY: both build slots held; waited Ns` (exit 75) | not a red gate: hand off or wait on a condition; never retry in a loop |
| waiting on a PR's checks | `python3 scripts/ci/pr_state.py <pr> --wait 600` — one bounded check (0/1/124), then leave; never a `gh pr checks` loop |
| `Refused: git push carries unfinished commits` | run `bash scripts/ci/push-check.sh`, finish or squash the named commits; `dispatch conveyor-git-doctor` if the cause is unclear |
| `[rejected]` / non-fast-forward | fetch and resume the same branch, never force |

## Services outside this repository

`lean4-prover` is **not** a crate here: its source of record is `nonagenticai/lean4-prover`
(public), and the deployed image is built by that repository's CI and published to ghcr. The
`scientific` app is an HTTP client only. Do not re-add a copy of the prover crate — a merge in
this repository does not reach the cluster (conveyor#803).

## Roles — load the skill for the work

| Work | Skill |
|---|---|
| Tranche review, tranche baselines, #302/#303 | `programme-manager` |
| Programme office: registers, change control, assurance calendar, unit protocol | `pmo-lead` |
| Change-management architecture, programme/tranche: architecture contract chain, ADM phase/plateau, Phase-G compliance, waiver/PDCA, just-in-time architecture, architecture runway, #395 (PR-CMA-01..03, CMA-AS-1) | `programme-architect` |
| Delivery-level design, analysis/architecture inception, contract request | `solution-architect` |
| Line-management strategic architecture: Motivation/Strategy model, business model, operating model, go-to-market, three-horizon, enterprise continuum (PR-LMA-01, LMA-AS-1) | `strategic-architect` |
| Line-management enterprise architecture: baseline/target, ADM profile, artefact standard, governance calendar, maturity/skills (PR-LMA-02, PR-LMA-03, LMA-AS-1) | `enterprise-architect` |
| Line-management domain architecture: bounded domain baseline/target, artefacts and views, standards conformance (PR-LMA-02/03 inputs, LMA-AS-1) | `domain-architect` |
| Change-management system architecture: system artefacts, non-functional requirements and architecture-runway enablers (PR-CMA-01/02 inputs, CMA-AS-1) | `system-architect` |
| ArchiMate models and ADM diagram artefacts (model → render → typed artefact) | `archimate-modeller` |
| Motivation/Strategy model authoring, strategy-set/campaign links and benefit traces under a declared allowlist | `strategy-architect` |
| UML models and design diagrams (8 diagram families / 25 element kinds) | `uml-modeller` |
| BPMN 2.0 process diagrams and procedure drafts (human review gate) | `bpmn-modeller` |
| Benefit profiles, baselines, transitions, realization | `benefits-manager` |
| Project brief and analysis/architecture inception | `business-analyst` |
| Project charter, WBS, baseline, gates, closure | `project-manager` |
| Output authoring, artefact standard, standards publication | `standards-author` |
| Standards fixpoint, closure evidence, independent acceptance | `quality-manager` |
| Release receipt, deployed identity, cutover, live probe | `release-manager` |
| Incident, runbook, mitigation, postmortem | `operations` |
| Flow protection: blocked cards, triage, remedy, escalation | `kanban-coach` |
| Systemic improvement: the six Gets, instrument, measurement, adoption | `kata` |
| Queue truth, claim, issue body, PR mechanics | `issue-pickup`, `issue-sweep`, `issue-create`, `issue-deliver` |
| The proof before a merge: the exact-sha gate, the red-run rule, the DoD gate, one bounded wait | `issue-verify` |
| The programme board's Status=Ready list: order, readiness check, claim and start a work package | `conveyor-ready-queue` |
| The programme board's Status=QA list: fresh verification, acceptance evidence, PASS/FAIL verdict | `conveyor-qa-queue` |
| A PR that will not enter or leave the merge queue; generated-file conflicts | `queue-operations` |
| A hook, guard or classifier refusal — the exact string and its sanctioned route | `conveyor-refusals` |
| The scheduled acceptance harness red on main; what it proves and does not | `conveyor-acceptance` |
| Stopping before merge; the handoff comment and the lane-scoped report | `conveyor-lane-handoff` |
| The delivery-item standard: one story, Gherkin `@verify` per scenario, INVEST DoR, per-scenario DoD | `bdd-delivery` |
| Charter, advance, gate and close a delivery unit as a `development_project` row | `delivery-unit` |
| Reconcile issue/PR/CI facts into the unit record; never invent the live digest | `programme-sync` |
| Commit and push mechanics on a lane; the failure table and its recovery route | `conveyor-git` |
| Tiered CI, the preflight compile loop, proven-push skip, queue batching, the ADR 0044 hierarchical branch/merge model | `conveyor-ci-flow` |
| Maturity and Skills Framework assessment (9 dimensions, 7 categories, plan) | `architecture-maturity` |
| RCDA decision cycle and architecture runway practice | `architecture-rcda` |
| Architecture Board operation (charter, sittings, decisions, compliance, waivers) | `architecture-board-operation` |
| TOGAF artefact taxonomy and mandatory metadata standard | `artifact-taxonomy` |
| Architecture principles authoring (AP-01…AP-33) and citation lint | `principles-author` |

A delivery is one issue, one lane and one unit row: `delivery-unit` owns the row,
`issue-deliver` owns the git/PR mechanics inside it, and `programme-sync` repairs the row from
GitHub facts. A step GitHub does not carry (the deployed digest, `/health`, the acceptance exit)
is `release-manager`'s; it is never invented.

**Separation of duties.** The role that builds a gate's subject never certifies it: the builder
hands a live or end-to-end part to a fresh verifier; the architect's own contract is approved by
the Board; the BCM's realization is accepted by the SRO. No session writes `owner`, `approved_by`,
`SRO` or an approval row on the owner's behalf — it prepares the evidence and the recommendation,
and the human signs. A question is an approval, and its decision records who decided.

## Agents — dispatch the one that answers the question

An agent is a card: one question, one artifact, a bounded budget. Its `tools:` line is its surface,
and it returns `NEEDS-SPLIT` plus its card's own verdicts — never a fix it was not asked for.

| Question | Agent |
|---|---|
| Is this issue still unclaimed, before any branch exists — or what does a claim refusal mean? | `conveyor-scout` |
| What did one declared gate return at this SHA, and what is the exit code? | `conveyor-gate` |
| What did one bounded wait return for this PR, and what is the first real error? | `conveyor-ship` |
| A commit or push failed and the cause is not in the table — what is the one safe next command? | `conveyor-git-doctor` |
| Which Status=Ready work package is next, is it actually ready, and claim and start it under ADR 0043/0044? | `conveyor-ready-worker` |
| Which Status=QA work package is next, and does its acceptance evidence pass the DoD gate (fresh verifier)? | `conveyor-qa-verifier` |

Every dispatch names a type the session already lists; a call with a missing or unknown type never runs (48 measured in the corpus — a wasted turn). A type created during a session resolves at the next session's start, so use `general-purpose` with the same card until then.

The table and `.claude/agents/` are checked against each other in both directions
(`scripts/check-skills.py`): an installed agent with no row is invisible, and a row with no agent
is a promise the repo cannot keep.

Current queue: `gh issue list --label unit --state open` (legacy units) and the open
`work-package` anchors (`gh issue list --label work-package --state open`). `status:blocked`
issues are not claimable. This file overrides the global `LANES` line for this repo: the lane's
one-PR rule is kept — from 2026-12-28 the unit of delivery is the **project** (one PR; its work
packages are commits or nested issues inside it, anchor issue `work-package` + `wp:<uuid>`,
work-package branch `wp/<project-key>-<wp8>-<slug>`, tasks as commits or nested issues; owner
direction 2026-12-27, ADR 0043, superseded); legacy in-flight lanes keep the unit issue and the
`issue/<n>-<slug>` branch.
