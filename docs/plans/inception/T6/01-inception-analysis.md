# T6 — Inception analysis

Project: T6 — Development project · Track: v2 · Tranche: 11 · Plan: docs/SPEC_V2.md §12
Work package: #4123 · original unit: #80 (closed 2026-12-24)
Baseline: main@4e18afdec9, 2026-12-30. Code citations were read at that commit; statements marked *live record* were read from the running programme on 2026-12-30.

- **Status:** draft — not reviewed, not approved. Version 1.0 stays the published version until a review replaces it.
- **Version:** 1.1 (1.0 published 2026-11-21, measured at main@70d31773)
- **Author / date:** conveyor programme session / 2026-12-30
- **Reviewer / review date:** pending / pending
- **Related project:** T6 — Development project · issues #80, #4120–#4124
- **Rationale:** version 1.0 said that the `dev.*` actions, the `development` type and the deploy record did not exist. They do now. This version states what is built, what is missing and which sources disagree.
- **Published document:** version 1.0 only; its id is in [`../README.md`](../README.md).
- **Contract:** the T6 architecture contract, version 2, approved 2026-12-30.
- **ADM phase / plateau:** A / PSA for the artefact (project row: G / HLD)
- **Entries:** current state, scope, stakeholders, requirements, reuse sources, build-vs-reuse decisions, dependencies, risks, contradictions, open questions.
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §5.2, §5.4, §5.8, §6.4, §9.1, §9.3 and §12 T6; realized by #80 and the T6 work packages; reuse sources cited below; project dependencies P0, T13, T5.
- **Links:** see the last section.

## Current state

### What exists

| Part | State | Source |
|---|---|---|
| Project type | `development` is seeded with eight phases and the gates design, merge and deploy | `seed/catalogue.json` (`kind: project_type`, `code: development`) |
| Delivery record | one row per change, one row per step, one closure row, all tenant-scoped | `migrations/0068_development_project.sql` (`development_project`, `development_step`, `development_closure`) |
| Record actions | sixteen `development_projects.*` actions, from `charter` to `close` | `crates/actions/src/development.rs` |
| Named family | `dev.open`, `dev.implement`, `dev.verify`, `dev.merge`, `dev.release`, `dev.rollback`: thin wrappers over the record actions | `crates/actions/src/development.rs:dev_open` … `:dev_rollback` |
| Order and closure | a skipped step is refused `409 step_out_of_order`; closure needs seven steps, three approved gates and an independent reviewer | `:ensure_predecessors`, `:development_projects_close` |
| Independent decision | the implementer and the requester cannot decide a development gate; a tenant with one person may, and the decision records the waiver. The waiver covers the decision only: `pr_merge` still refuses `409 self_approved` and closure needs another reviewer. The delivery run does not repeat that check; it reads the gate's status | `crates/proof-core/src/approval.rs:decide_separation`; `crates/store/src/approval.rs` (`sole_holder_waiver`); `:require_distinct_approval`; `crates/actions/src/executor/delivery.rs:gate_step` |
| Merge | needs a green CI step, a human review, an approved merge gate and the exact CI head | `:development_projects_pr_merge` |
| Auto-merge policy | `approval_policy` carries `approver_kind`, `conditions` and `expires_at`; the merge gate reads them | `migrations/0068_development_project.sql`; `:merge_gate_policy` |
| Deploy and live check | the deploy patches the workload image and reads it back; the live check accepts only a 200 from the deployed digest | `:development_projects_deploy`, `:development_projects_live_verify` |
| Rollback | the deploy gate refuses a missing or untested plan; the rollback restores the previous revision and probes it | `:development_projects_deploy_gate`, `:development_projects_rollback` |
| Gate set | protected paths, required checks and an auto-merge flag per repository; the implementer cannot change it | `migrations/0268_dev_gate_set.sql`; `:dev_gate_set_set` |
| Delivery run | a run checks, tests, opens the pull request, waits for two human gates, and merges | `crates/actions/src/executor/delivery.rs` |
| Ready and done (RQ-01) | a run starts only from a work-package spec whose INVEST criteria are met | `crates/actions/src/control/run_create.rs:assert_work_package_ready_tx` |

**What has run.** In the live record two conveyor changes are closed: #837 (2026-11-27) and #1565 (2026-12-06). Both records were created after the pull request had merged, so their gates did not control the merge. The review of #837 was decided by a service account, and the CI head recorded for #1565 is not the final head of its pull request. Three more, #2011, #2012 and #2014, had their review and merge gates approved before the merge, reached the live check on 2026-12-11 and are not closed. All five recorded the image digest of a rollout as evidence; none carries the read-back that `development_projects.deploy` writes, and none of the live checks carries the observation fields of `development_projects.live_verify`. The deploy action has a recorded live run only on disposable workloads, on 2026-12-21 (`docs/evidence/t6/production-deploy-rollback.json`). A delivery run merged a prepared change in a scratch repository on 2026-12-29; it has no deploy step.

### What is missing

| Gap | Evidence |
|---|---|
| **No merge reads the protected paths.** They are stored and returned, nothing more. | `:development_projects_pr_merge` does not load the gate set; #4607, open |
| **`pr_merge` does not read the required checks either.** The delivery run and `work_package.pr_merge` do. | `crates/actions/src/executor/delivery.rs`; `crates/actions/src/integrations/work_package_pr.rs` |
| **`dev.open` refuses the branch names that ADR 0043 prescribes.** It accepts only `issue/<n>-…`, so a `wp/…` lane gets `409 lane_not_pushed`. It compares the name; it does not check that the branch was pushed. | `:dev_open`; no issue found on 2026-12-30 |
| **Nothing in the delivery run writes the change.** The coding service has no `implement` job kind, so the change must already be on the branch. | header of `crates/actions/src/executor/delivery.rs`; `docs/plans/delivery-drill-c1.md` |
| **The delivery run stops at the merge.** Rollback plan, deploy, live check and closure are separate calls. | same header, steps 1–9 |
| **Auto-merge cannot see its track record.** The revert count is the constant 0 and the green-run count is 0 or 1, so a revert limit never trips and a policy that asks for two or more green runs is never met. | `:merge_gate_policy` |
| **Evidence can go unchecked.** For a repository that is not registered, or has no synced GitHub facts, the pull-request, CI and merge steps are accepted as the caller states them. | `:verify_step_against_github_facts` |
| **No dependency repository has been delivered.** §12 asks for conveyor and one dependency repository. The live record holds 14 development rows: 11 for conveyor, 3 for the scratch repository. | live record, `development_projects.list` |
| **A failed live check cannot be recorded by the action that measures it.** It returns an error and writes no step. Rollback requires a recorded failure, so someone must enter it by hand. | `:development_projects_live_verify`, `:development_projects_rollback` |
| **No live rollback across a non-additive migration.** Only the refusal has a test. | `docs/evidence/t6/README.md`; `crates/actions/tests/development_project.rs::an_application_rollback_across_a_non_additive_migration_is_refused` |

## Scope

**In scope** (SPEC_V2 §6.4, §9.1; T6 boundary in `docs/plans/architecture/a3-remediation-plan.json`): the record of one change on one repository and one lane, its review, merge and deploy gates, its live check and rollback, the `dev.*` family, and the rule that a project cannot change what judges it. T6 owns AS-09, AS-29 and BS-09 in that plan and supports AS-08.

**Out of scope:** the tool broker (T13), the improvement loop (T5), incident handling and cluster operations (T7), the CI workflows, and shared infrastructure, which §9.1 keeps as a human-run change.

**Ownership.** T6 owns AS-09 and AS-29: the plan and the contract approved on 2026-12-30 say so, and SPEC_V2 §12 and the delivered code (#80, #1420) support it. T13 and T16 support AS-29. The service catalogue still places AS-09 under C-03 and BS-03, T3's capability and service; that is a contradiction to correct. **BS-09 is open:** the plan and the contract name T6, but no independent source confirms it, and the service contains AS-30, which is T7's.

## Stakeholders

| Who | Interest | Source |
|---|---|---|
| Implementer (person or job) | delivers the change; never decides its gates | SPEC_V2 §5.4, §9.1 |
| Independent reviewer | decides the review gate; is not the implementer | §9.1 step 6 |
| Merge approver and deploy approver | take two separate decisions | §9.3 |
| Project manager job | charters, plans and routes gates; cannot approve its own | §6.1, `pm.*` |
| Architecture Board | decides changes to gates and judging surfaces | §9.3; refusal text of `:development_projects_change_judging_surface` |
| Business change manager | owns benefit B3 | `seed/programme-definition.json` |
| Release manager | should own the release; the plan names a gate where it needs a seat | `docs/plans/architecture/resource-gap-analysis.md`, row C-09 |
| Owner of a dependency repository | must allow an agent project in its own change protocol | §9.1 |

No person is named here: the seats that the record leaves empty are for the owner to fill.

## Requirements

| Id | Requirement | State on 2026-12-30 | Work package |
|---|---|---|---|
| RQ-01 | every work package has a story, a verifiable scenario set, a met Definition of Ready and evidence for Done (SPEC_V2 §5.8, D69) | the refusals are on main; the tests that prove each cause separately are on the T6 project branch | #4123 |
| RQ-06 | whoever builds or requests a change does not approve it; a sole holder's waiver is recorded (§5.4, D77) | the refusals are on main; the deploy-gate test is on the T6 project branch | #4124 |
| CON-07 | one service, one database, one database user | not met: `scripts/db-roles.sql` does not revoke public access (the contract tracks this under #4126, T7's CON-07 package, open) | #4121 |
| CON-08 | no local Rust compilation | not met: `scripts/ci/gate-affected.sh` (#4588, open) and `scripts/ci/gate.sh` still compile locally | #4122 |

The project gate in §12 adds: a real feature lands through every step on conveyor **and one dependency repository**, the project cannot change its own gates, and rollback is tested. The first is shown for conveyor only, and no single row shows it in full: the two closed rows were recorded after the merge, and the three rows gated before the merge are not closed. The second holds for the repository gate set, which refuses the implementer. For the approval policy and the instrument, `development_projects.change_judging_surface` refuses. But `approval_policies.set` does not check whether the caller is an implementer: waiving a gate or handing it to a rule through an `auto` policy needs a separate approval, while another change, such as the number of decisions, needs only the `approvals:write` scope (`crates/actions/src/control/policies.rs:approval_policies_set`). The second does not hold for files on a protected path. The third has a live exercise for additive changes only.

The sources disagree on benefit B3. `seed/programme-definition.json` records that no instrument exists. The live record holds a baseline of 0, one measured run (#1565) and the status realized. Its target is one self-development run that reaches live verification on evidence, and a second that is repeatable. This document does not claim the benefit.

## Reuse sources

| Source | Analysis question | Answer today |
|---|---|---|
| `crates/actions/src/integrations/github.rs` and the `github.*` gateway actions | Can pull requests be read and merged without a second credential path? | T6 opens and merges through the gateway, which holds the credential. `work_package.pr_merge` uses the direct client, so two merge routes exist. |
| `crates/store/src/approval.rs` | Where does the independent-approver rule live? | In `record_decision_tx`, which records a decision made through `approvals.decide` and refuses the implementer and the requester. It is not the only writer: review outcomes, meetings and board decisions have their own, and the merge and tool-publication policies each record a `rule` decision through theirs. The merge one is T6's (#658, `crates/store/src/development.rs:auto_approve_tx`). A meeting cannot decide a development gate. |
| `crates/actions/src/pm/mod.rs` | Which gates does the project manager route? | Project gates. The three development gates are opened by `development_projects.*`. |
| `crates/actions/src/ops/` | Can deploy and rollback use the operations client? | Yes: deploy uses its cluster client, rollback calls `ops.k8s_rollback`. |
| `.github/workflows/ci-public.yml` | Which verdict judges a change? | GitHub's checks at the pull-request head. |
| Coding service (estate capability, own repository) | Which operations can it run? | Workspaces and check and test jobs. Not the writing of a change. |
| T13 broker (`crates/actions/src/broker.rs`) | Does a delivery go through `tools.call`? | No. The delivery run checks the release's tool grants, then calls the actions through the registry. |
| GitHub REST API (upstream) | What pins a merge? | The head commit that CI judged. |

## Build vs reuse

- **Delivery record: built.** Version 1.0 of the design preferred existing tables. The code has three tables of its own (`migrations/0068_development_project.sql`).
- **Gates and decisions: reused.** Development gates are `approval` rows with kind `development`.
- **`dev.*`: composed.** The family adds names, not a second lifecycle (comment above `:dev_open`, #1420).
- **CI: reused unchanged.** T6 reads the verdict and never replaces it.
- **Deploy: built on the operations client.** Version 1.0 left the cluster write to people. The code now patches the image itself after an approved deploy gate.
- **Protected-path refusal: still to build**, at every place that merges (#4607).

The options behind these choices are in the architecture analysis of #4124, `03-architecture-analysis.md`.

## Dependencies

T6 needs P0, T13 and T5 (`seed/programme.json`; project edges open in the live record). Each T6 work package lists the same eleven prerequisite packages.

| Project | Packages | Live record | Plan on main and issues | What T6 uses today |
|---|---|---|---|---|
| P0 — programme definition | 3 | open | `accepted`; #3938, #3939, #3940 closed 2026-12-29 | output standard, programme rows |
| T13 — tool platform | 4 | open | `open` | tool grants of the delivery run |
| T5 — kata | 4 | open | `open` | nothing: `development.rs` calls no `kata.*` action, although that family is registered |

So **0 of 11 are accepted in the live record**. Tranche 11 is **planned, not authorised**. The code exists; that is not the same as an accepted prerequisite.

## Risks

- **R1 — a change weakens its own gate.** A pull request can edit a protected path and merge through conveyor. Check: #4607's refusal `409 dev_gate_protected`; it does not exist yet. `main` also does not require a code-owner review (`.github/CODEOWNERS`).
- **R2 — green CI is read as approval.** Check: `crates/actions/tests/development_project.rs::the_implementer_cannot_decide_its_own_merge_gate` and the `review_gate_pending` refusal of `pr_merge`.
- **R3 — a record is written after the fact.** Steps can be recorded by hand, and without synced facts nobody contradicts them. Late recording has happened: see #837 and #1565 under "What has run". Check: `crates/actions/tests/development_closure_receipt.rs::a_fabricated_run_id_is_refused` at closure; no check covers an unregistered repository before that.
- **R4 — an action name is trusted for more than it does.** `dev.merge` opens the merge gate and `dev.release` opens the deploy gate; neither merges nor deploys. Check: compare the table in `docs/plans/architecture/services/AS-29-development-execution.md` with the wrappers.
- **R5 — auto-merge is switched on with limits that do not work.** Check: `:merge_gate_policy` reads the constant revert count. The live policy asks for a person, so the risk is latent.
- **R6 — a destructive migration cannot be rolled back in practice.** Check: a live exercise, which is not recorded.
- **R7 — work starts on unaccepted prerequisites.** Check: `work_package.pr_merge` refuses a package whose `needs` are not accepted (`crates/actions/src/integrations/work_package_pr.rs`); a merge made outside conveyor does not pass that check.
- **R8 — a secret or private address leaks.** Check: the `secret-scan` and `no-private-refs` jobs of `.github/workflows/ci-public.yml`.

## Contradictions between sources

These are recorded, not resolved. Each needs its owner to correct one side.

| Subject | One source | Another source |
|---|---|---|
| P0 packages | accepted: plan on main, closed issues | open: live record |
| Tranche 11 | authorised 2026-11-30: `docs/plans/T6/evidence.md`, `docs/evidence/t6/README.md` | planned: `docs/plans/architecture/a3-rebaseline-2026-12-26.md` and the live record |
| T6 itself | closed: `a3-remediation-plan.json`; #80 closed as completed | active and reopened, with five open work packages: live record |
| T5, T13 and P0 edges | "delivered before this close": retrospective architecture analysis of 2026-11-28 | open: live record |
| Gate protection | gap closed, protected-path change refused: published gap analysis of 2026-12-29 | no merge reads the paths: code, #4607 and the approved contract |
| T6's own development row | T6 is reported as built and proven | the row for #80 is chartered and has no steps: live record |
| Drill evidence | the pull-request step of both drill rows of 2026-12-21 names #3136 | #3136 is an issue, not a pull request |
| Benefit B3 | no baseline, no instrument: `seed/programme-definition.json` | baseline 0, one run, status realized: live record. The run is #1565, recorded after its merge, and the target also asks for a repeatable second run |
| Deploy applier | outside T6: approved Statement of Architecture Work of 2026-12-03 | built in T6 on 2026-12-23: `:development_projects_deploy`, #3266 |
| Acceptance ids | T6.1–T6.3 in #4123, #4124 and `seed/programme-definition.json` | their test file was removed in #4533; the plan replaces them with `svc-09.*` and `svc-29.*` |

## Open questions

1. **Which dependency repository?** Still open from version 1.0. No charter names one.
2. **May conveyor write to the cluster in a delivery?** The published design 1.0 says a project proposes a deploy and never applies one (D6). The code applies it. Version 1.1 of the design (#4120) follows the code, but it is a draft; no approved decision reconciles the two. The approved Statement of Architecture Work of 2026-12-03 also places the deploy applier's implementation outside T6.
3. **Is a reviewer job wanted?** §9.1 names an independent reviewer job. The delivery run has a human review gate and no reviewer job.
4. **Who owns BS-09?** See Scope.
5. **Should `dev.open` accept `wp/…` lanes?** ADR 0043 prescribes them; the action refuses them.

Question 4 of version 1.0, whether T6 ships the reader for earned auto-merge, is answered: it is built, with the limits named above.

## Links

- Work package #4123; related #80, #4120, #4121, #4122, #4124, #4126, #4588, #4607.
- `docs/SPEC_V2.md` §5.2, §5.4, §5.8, §6.4, §9.1, §9.3, §12 T6, D34, D69, D77.
- `docs/decisions/0043-work-package-pr-lineage.md`, `docs/decisions/0044-hierarchical-branch-merge-ci.md`.
- `00-project-brief.md`, `02-architecture-design.md` (published as version 1.0 on 2026-11-21; the design has a 1.1 draft, #4120).
- `docs/plans/architecture/services/AS-09-delivery-project-record.md`, `docs/plans/architecture/services/AS-29-development-execution.md`.
- `docs/plans/T6/evidence.md`, `docs/evidence/t6/README.md`.
