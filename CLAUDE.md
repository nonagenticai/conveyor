# conveyor — session entry contract

Read, in order: `docs/SPEC.md` → `docs/plans/00-INDEX.md` → `docs/plans/03-DELIVERY.md` → the
`S##` slice plan you are building.

**Work is claimed by a GitHub issue, never by conversation or by a branch you create first.**

- Before `git checkout -b` / `git switch -c` / `git worktree add -b`, run the `issue-pickup`
  skill or perform its four checks. No issue → no branch → no work.
- An issue body follows `03-DELIVERY.md`'s **issue content contract**: Definition of Ready, BDD
  acceptance per part, typed dependencies, Definition of Done. `issue-pickup` refuses an unready
  issue; `issue-deliver` refuses to merge before the DoD.
- One issue = one branch `issue/<n>-<slug>` = **exactly one PR** (`Closes #<n>`). Slices are
  commits on that branch; they never get their own PR.
- The PR opens only when the issue's acceptance command is green locally; the diff-scoped
  pre-PR gate is `bash scripts/ci/gate-affected.sh`. No draft PRs, no push/draft to probe CI. The
  CI budget is **2 full runs per issue**: the PR's full CI and its merge, plus at most one fix run
  after a red; preflight dispatches are the compile loop and are not counted.
- Work in `.worktrees/issue-<n>`; never commit in this shared root checkout.
- Two repo-level guards enforce the two rules (`.claude/settings.json`): a `git commit` in the
  shared root is denied, and `gh pr create` is denied unless the head is `issue/<n>-*` and the body
  carries `Closes #<n>`. Both fail open on an unparseable command; the text above is authoritative.
- Stopping before merge? Write the `<!-- handoff -->` comment from `03-DELIVERY.md`. Never end
  on a verbal status.

## Refusals you will hit

A hook refused you — that is the control working. The full catalog with the exact strings is the
`conveyor-refusals` skill; the short version:

| Refusal | Sanctioned route |
|---|---|
| `BLOCKED: bare \`cargo test\` compiles locally` | `~/.claude/scripts/cargo-guard.py test <same args>`; the verdict is `preflight.yml` |
| `Refused: … threw the exit code away` | keep the status: `set -o pipefail` / `PIPESTATUS`; report the exit you measured |
| `Blocked: sleep N followed by: …` | `Monitor` with an until-loop, or `run_in_background: true` |
| `#NNNN was MERGED … covers this work` | `gh pr view NNNN`; same unit → report where it is, different → `FLEET_CLAIM_OVERRIDE="why"` |
| `\`issue/…\` is already pushed … claims this work` | resume on that branch; never force-push or fork a parallel one |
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
| Architecture contracts, ADM phase/plateau, compliance, waiver, #395 | `programme-architect` |
| Delivery-level design, analysis/architecture inception, contract request | `solution-architect` |
| ArchiMate models and ADM diagram artefacts (model → render → typed artefact) | `archimate-modeller` |
| UML models and design diagrams (five diagram families) | `uml-modeller` |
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
| A PR that will not enter or leave the merge queue; generated-file conflicts | `queue-operations` |
| A hook, guard or classifier refusal — the exact string and its sanctioned route | `conveyor-refusals` |
| The scheduled acceptance harness red on main; what it proves and does not | `conveyor-acceptance` |
| Stopping before merge; the handoff comment and the lane-scoped report | `conveyor-lane-handoff` |
| The delivery-item standard: one story, Gherkin `@verify` per scenario, INVEST DoR, per-scenario DoD | `bdd-delivery` |
| Charter, advance, gate and close a delivery unit as a `development_project` row | `delivery-unit` |
| Reconcile issue/PR/CI facts into the unit record; never invent the live digest | `programme-sync` |
| Commit and push mechanics on a lane; the failure table and its recovery route | `conveyor-git` |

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
and it returns `DONE` / `BLOCKED` / `NEEDS-SPLIT` — never a fix it was not asked for.

| Question | Agent |
|---|---|
| Is this issue still unclaimed, before any branch exists — or what does a claim refusal mean? | `conveyor-scout` |
| What did one declared gate return at this SHA, and what is the exit code? | `conveyor-gate` |
| What did one bounded wait return for this PR, and what is the first real error? | `conveyor-ship` |
| A commit or push failed and the cause is not in the table — what is the one safe next command? | `conveyor-git-doctor` |

Every dispatch names a type the session already lists; a call with a missing or unknown type never runs (48 measured in the corpus — a wasted turn). A type created during a session resolves at the next session's start, so use `general-purpose` with the same card until then.

The table and `.claude/agents/` are checked against each other in both directions
(`scripts/check-skills.py`): an installed agent with no row is invisible, and a row with no agent
is a promise the repo cannot keep.

Current queue: `gh issue list --label unit --state open`. `status:blocked` issues are not
claimable. This file overrides the global `LANES` line for this repo: the lane's one-PR rule is
kept, but the unit is the issue and the branch carries its number.
