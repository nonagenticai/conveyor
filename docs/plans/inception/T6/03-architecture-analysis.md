---
document: T6/architecture-analysis
version: 1
status: draft
project: T6
category: architecture-analysis
phase: G
plateau: HLD
owner: solution-architect
reviewer: pending
review_date: pending
---

# T6 — Architecture analysis

Work package #4124 · baseline main@4e18afdec9, 2026-12-30. Code citations were read at that commit.
Statements marked *live record* were read from the running programme on 2026-12-30.

This document explains which options T6 had, what was chosen and where that choice is written down.
It is new in this folder: the programme publishes a short retrospective analysis of 2026-11-28 in this
category, and `02-architecture-design.md` is a design. It is a draft. It approves nothing, and where
the sources record no choice it says so.

## Current state

T6 lets conveyor change itself under gates. One row describes the change: one repository, one lane,
one implementer. Each step adds one immutable row of evidence. People decide between the steps.

| Building block | What it does today | Source |
|---|---|---|
| Record | `development_project`, `development_step`, `development_closure` | `migrations/0068_development_project.sql` |
| Record actions | sixteen `development_projects.*` actions | `crates/actions/src/development.rs` |
| `dev.*` family | names over the same actions: `dev.verify` opens the review gate, `dev.merge` the merge gate, `dev.release` the deploy gate | `crates/actions/src/development.rs:dev_verify`, `:dev_merge`, `:dev_release` |
| Decision rule (RQ-06) | the implementer and the requester are refused as deciders | `crates/proof-core/src/approval.rs:decide_separation` |
| Gate set | protected paths, required checks and an auto-merge flag per repository | `migrations/0268_dev_gate_set.sql`; `crates/actions/src/development.rs:dev_gate_set_set` |
| Delivery run | tests a prepared change, opens the pull request, parks at two human gates, merges the tested head | `crates/actions/src/executor/delivery.rs` |
| Release | patches a workload image, checks it live, restores the previous revision | `crates/actions/src/development.rs:development_projects_deploy`, `:development_projects_live_verify`, `:development_projects_rollback` |

**Live record.** The three development gates ask for one human decision and forbid self-approval.
Conveyor's own repository has a gate set. Two conveyor changes are closed (#837, #1565), both recorded
after their merge. Three more passed their review and merge gates before the merge and reached the live
check, but are not closed. No row names a dependency repository.

**Not built.** No merge reads the protected paths (#4607). The inception analysis,
`01-inception-analysis.md` (version 1.1, #4123), lists every gap with its evidence.

## Options considered

"Recorded" names the place where the choice is written. No source found for these choices names an
approver, except where the table says that an owner decided. Pros and cons are this analysis's own
unless a source is named.

### 1. How to keep a change honest

| Option | For | Against | Outcome |
|---|---|---|---|
| A checklist and a promise | no code; works for any repository | cannot refuse a merge | refused |
| A second CI system for conveyor | could enforce its own rules | duplicates the existing gate and splits the record | refused |
| **A typed row on the existing primitives** | every step can be queried; every gate is decided by someone else | steps can still be recorded by hand, so facts must be checked against GitHub | **chosen** |

Recorded: the retrospective architecture analysis of 2026-11-28 (exported under
`programme/t6/architecture-analysis/`) gives all three with the reasons in the first two rows. The
published candidate-solutions catalogue of 2026-12-29 repeats them. Both were written after the
code, which merged on 2026-11-24 (#658).

### 2. Where the record lives

| Option | For | Against | Outcome |
|---|---|---|---|
| Existing project, plan and closure rows only | no new table; no fact stored twice | nothing holds the lane, the implementer or an ordered step; order cannot be a database rule | chosen in design 1.0 (D1) |
| **Three tables beside the project row** | one row per step, enforced by a unique key; closure is append-only | three more tables to govern; the project row and this row can disagree | **built** |
| A separate `dev_release` table for deploy and rollback | one row for release metrics | a second place for evidence of the same change | chosen in design 1.0 (D5), not built |

Recorded: D1 and D5 in version 1.0 of `02-architecture-design.md` for the plan; the header of
`migrations/0068_development_project.sql` for what was built. Version 1.1 of the design (#4120)
rewrites D1 and D5 to the built form. **It is a draft, so no approved decision replaces them yet.**

### 3. What `dev.*` means

| Option | For | Against | Outcome |
|---|---|---|---|
| Drop the names and use `development_projects.*` | one vocabulary | the specification (§10.4) names the family | not chosen |
| A second lifecycle with its own store | could merge and deploy in one call | two records of one change; two places to enforce a gate | not chosen |
| **Thin wrappers over the existing actions** | one store and one gate path | the names promise more than they do: `dev.merge` does not merge, `dev.release` does not deploy | **chosen** |

Recorded: an owner decision of 2026-12-03, in the comment above `dev_open` in
`crates/actions/src/development.rs` (#1420). It settles that the specification stays and the family
composes the existing path. The table in
`docs/plans/architecture/services/AS-29-development-execution.md` still describes the names as if they act.

### 4. Who writes the change

| Option | For | Against | Outcome |
|---|---|---|---|
| A coding job through T13's broker | every call is metered and limited | the coding service has no job kind that writes a change | chosen in design 1.0 (D2), not built |
| Conveyor drives git itself | no outside dependency | a second git and credential path | rejected in D2 |
| **A person or agent prepares the branch; conveyor tests and merges it** | works today; the tested commit is the merged commit | self-development stops short of writing its own change | **in use** |

Recorded: D2 for the plan; the header of `crates/actions/src/executor/delivery.rs` and
`docs/plans/delivery-drill-c1.md` for the practice. The drill plan calls authorship a separate open
question. **No choice for the final form is recorded.**

### 5. How a change is kept from weakening its own gate

| Option | For | Against | Outcome |
|---|---|---|---|
| Workflow filter or CODEOWNERS | GitHub enforces it for every merge route | the pull request can edit the same files; required code-owner review blocked self-authored pull requests | rejected in D3; the review requirement was dropped on 2026-12-25 (`.github/CODEOWNERS`) |
| **Refusal at the merge action** | sits outside the pull request; can demand an approval of the exact head | covers only merges made through conveyor, and every such route must call it | **chosen, not built** |
| Forbid protected changes in development projects | simplest rule | conveyor could never improve its own pipeline or migrations | not recorded as considered |

Recorded: D3 and invariant I4 in `02-architecture-design.md`; an owner decision of 2026-12-30 that the
refusal is enforced, in #4607. Until that lands, "the project cannot change its own gates" is true for
the repository gate set. For the approval policy, only the project's own action refuses;
`approval_policies.set` has no implementer check. There, waiving a gate or giving it an `auto` policy needs
a separate approval. Changing the number of decisions, or naming `agent`, `service`, `rule` or
`triage_agent` as the approver kind, does not (`crates/actions/src/control/policies.rs:approval_policies_set`).
A gate that accepts a rule can also be settled by a delegated decision, which is recorded as `rule`.

### 6. Who approves (RQ-06)

| Option | For | Against | Outcome |
|---|---|---|---|
| The reviewer job's verdict is the approval | fast; no waiting | a machine approves a machine's work | rejected in D7 |
| **One human decision by someone other than implementer and requester** | clear accountability; one check covers every decision made through `approvals.decide` (the other writers are in the inception analysis) | waits for a person | **chosen; the default** |
| Two decisions on every gate | strongest control | a small team cannot meet it | available per gate as `required_decisions`, not the default |
| Sole-holder waiver | a tenant with one person can record the decision; `pr_merge` and closure still need another approver | it is self-approval; it must be visible | allowed as an exception, recorded on the decision |
| Earned auto-merge | no wait for low-risk changes | its track record is not measured yet | built for the merge gate only, off by default |

Recorded: SPEC_V2 §5.4 and D77 for the rule and the waiver, D34 and §9.3 for auto-merge, D7 and D8 in
the design. In `:merge_gate_policy` the revert count is the constant 0 and the green-run count is at
most 1. A revert limit therefore protects nothing today.

### 7. One release or two decisions

| Option | For | Against | Outcome |
|---|---|---|---|
| Merge and deploy in one approval | one wait | a green build would release itself | rejected in D4 |
| **Separate merge and deploy gates** | a merge can wait; the deploy gate can demand a tested rollback | two waits | **chosen and built** |

Recorded: D4, SPEC_V2 §9.3 and D34.

### 8. Who changes the cluster

| Option | For | Against | Outcome |
|---|---|---|---|
| Propose a manifest change; a person or Flux applies it | manifests stay the source of truth; no cluster right for a delivery | the live result must be read back separately | chosen in design 1.0 (D6) |
| **Patch the workload image after an approved deploy gate** | deploy, read-back and rollback form one record | the running image can differ from the manifest; a delivery needs a cluster right | **built** |

Recorded: D6 for the plan. For the reversal there is code and a drill
(`docs/evidence/t6/production-deploy-rollback.json`), and the 1.1 design draft (#4120), which rewrites D6
but keeps I9, "a dev job performs no cluster write". **No approved decision was found.** The approved Statement of
Architecture Work of 2026-12-03 also places the deploy applier's implementation outside T6. The candidate-solutions catalogue of 2026-12-29 contradicts itself here:
it accepts the deploy applier and rejects direct cluster writes citing D6.

## Risks

| Risk | What breaks | Check |
|---|---|---|
| One merge route forgets the protected-path check | a change alters its own workflow or migration | #4607 must cover every route; it lists the gateway merges and the direct client (`work_package.pr_merge`, `content.page_merge`) |
| A merge happens outside conveyor | the record claims a gate that never ran | closure resolves the CI run and merge commit (`crates/actions/tests/development_closure_receipt.rs`); it does not show which route merged |
| `pr_merge` ignores the required checks | a change merges on a green step that covers too little | none today; the delivery run and `work_package.pr_merge` do read them |
| Evidence is accepted unchecked | an unregistered repository, or one without synced facts, records whatever the caller states | `:verify_step_against_github_facts`; no refusal exists for that case |
| The patched image and the manifest differ | a later reconcile may undo or repeat a release | none found; not measured |
| Rollback meets a destructive migration | the old binary cannot use the new schema | refusal test `::an_application_rollback_across_a_non_additive_migration_is_refused`; no live exercise |
| The sole-holder waiver becomes routine | RQ-06 holds on paper only | the waiver is on each decision (`sole_holder_waiver`); `pr_merge` refuses `409 self_approved` (`:require_distinct_approval`), but the delivery run reads only the gate's status (`crates/actions/src/executor/delivery.rs:gate_step`); test `::the_sole_holder_implementer_decides_its_own_merge_gate` |
| A failed live check is entered by hand | `live_verify` returns an error and writes no step, but rollback needs a recorded failure | none; see `:development_projects_live_verify` and `:development_projects_rollback` |
| Readers trust action names | an operator believes `dev.release` deployed | correct the AS-29 table or the names |
| A `wp/…` lane cannot use `dev.open` | work packages skip the named entry point and call `development_projects.charter`, which has no claim check | `:dev_open`; no issue found on 2026-12-30 |

The two tests are in `crates/actions/tests/development_project.rs`.

## Dependency map

T6 needs P0, T13 and T5. Each T6 work package waits for the same eleven prerequisite packages.

| Needs | For | Packages accepted, live record | What other sources say |
|---|---|---|---|
| P0 — programme definition | output standard, programme rows, gates | 0 of 3 | the plan on main says 3 accepted; #3938, #3939 and #3940 are closed |
| T13 — tool platform | the tool grants of a delivery run; the broker that D2 expects | 0 of 4 | the plan also says open |
| T5 — kata | the improvement loop that proposes changes and reads results | 0 of 4 | the plan also says open |

**0 of 11 are accepted.** The retrospective analysis of 2026-11-28 says these dependencies "were
delivered before this close". The live record does not support that. The code T6 calls exists; its
acceptance does not.

The order this forces:

1. The P0, T13 and T5 packages are accepted, and tranche 11 is authorised. Today it is **planned, not
   authorised**. `docs/plans/T6/evidence.md` still says that it was authorised on 2026-11-30.
2. The five T6 packages (#4120–#4124) can then be accepted, each on evidence at its merged commit.
3. The protected-path refusal (#4607) must be on main before the §12 gate can be claimed in full.
4. A delivery on a dependency repository comes after that. Its owner must allow agent projects.

Projects that wait for T6 in the live record: T12 and T15.

| Works with | Boundary |
|---|---|
| T7 — operations | owns `ops.*`; T6 calls `ops.k8s_rollback` |
| T3 — project delivery | owns C-03 and BS-03, where the catalogue places AS-09 |
| T13 and T16 | supporting projects for AS-29 |
| Coding service | runs check and test jobs and holds the GitHub credential |

**Ownership.** T6 owns AS-09 and AS-29: the plan and the contract approved on 2026-12-30 say so, and
SPEC_V2 §12 and the delivered code (#80, #1420) support it. T13 and T16 support AS-29. The service
catalogue still places AS-09 under C-03 and BS-03, T3's capability and service; that is a contradiction to
correct. **BS-09 is open:** the plan and the contract name T6, but no independent source confirms it, and
the service contains AS-30, which is T7's.

## Decisions

This analysis takes no new decision. It finds:

| Subject | State |
|---|---|
| Typed row, wrappers, separate gates, human approval | chosen, recorded and built |
| Refusal on protected paths | chosen and recorded; not built |
| Own tables instead of existing rows (D1, D5) | built; the design draft 1.1 follows it, without approval |
| Conveyor applies the deploy (D6) | built against design 1.0; outside T6 in the approved Statement of Architecture Work; the 1.1 draft follows the code; needs a decision by the Architecture Board |
| Who writes the change (D2) | open |
| Which dependency repository comes first | open |
| Ownership of BS-09 | open |

Recommendation for the Board: confirm the built deploy action only for workloads whose manifest does
not pin the image, or require a manifest change in the same delivery. This is advice, not a decision.

## Artefacts

- `docs/plans/inception/T6/02-architecture-design.md` — the design, D1–D8 and I1–I9. Version 1.0 is published;
  1.1 is a draft of #4120. "Design 1.0" above means the published version.
- `docs/plans/inception/T6/01-inception-analysis.md` — current state, scope, requirements and contradictions.
- `docs/plans/architecture/services/AS-09-delivery-project-record.md` and
  `docs/plans/architecture/services/AS-29-development-execution.md` — service contracts and scenarios.
- `docs/decisions/0043-work-package-pr-lineage.md`, `docs/decisions/0044-hierarchical-branch-merge-ci.md`
  — branch and merge model that T6 must follow.
- `docs/SPEC_V2.md` §5.4, §6.4, §9.1, §9.3, §10.4, §12 T6; D34, D69, D77.
- Published in the programme on 2026-12-29: gap analysis, candidate solutions, project context diagram,
  benefits diagram, implementation plan and compliance review for T6. The gap analysis marks the
  protected-path gap closed; the code does not support that.
