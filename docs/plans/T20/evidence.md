---
document: T20/evidence
version: 1
status: draft
project: T20
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-12-07
artifact_kind: evidence
phase: G
plateau: capability
---

# T20 — Org charts, the chain of command and RACI: implementation evidence

## Claim

This is the draft evidence register for T20 (artefact T20-A1 in `docs/plans/T20/artifact-register.md`).
It records what the repository carries on 2026-12-07, measured in git and in the migration ledger. It
does not assert a passing result that was not read: no suite, CI conclusion, live deployment, live
database or live record was exercised by the preparation session. The delivery session runs the gates
in **Verification**, replaces each "to record" with the captured result, and only then moves this
document past `draft`.

Two status words are used in this exact sense:

- **recorded** — the named commit is an ancestor of `origin/main`, or the named file, migration ledger
  row, test function or spec exists in the tree and was read by this session.
- **to record** — the proof the plan's acceptance demands has no artefact in the repository yet: a
  live deployment or database fact, an executed test or Playwright result, a CI conclusion, or a live
  record id.

`recorded` is not "passed here". A recorded test function is a scenario's evidence location; the pass
is recorded only when the delivery session captures the run.

Measurement provenance: all seven unit commits were checked with
`git merge-base --is-ancestor <sha> origin/main` and all returned yes; the migration ledger rows were
read in `crates/store/src/migrate.rs`; `find docs/evidence -maxdepth 2 -iname '*t20*'` returned
nothing, so there is no T20 evidence tree under `docs/evidence/`.

## Unit evidence

The plan's §8 build-order text lagged the record; it was reconciled against the table below by
#3192 (2026-12-21). The table below is the measured state.

| Unit | Scope (plan §8) | Issue / PR / merged commit | Migration | Scenario evidence in the tree | Status |
|---|---|---|---|---|---|
| **U1** | `position`, `position_authority`, `position_delegation`; the two chains; `chain_of_command` | #1130, PR #1133, `83651b379` | `0119_organisation_position.sql`; ledger `(119, "organisation position")` at `crates/store/src/migrate.rs:497–500` | `crates/actions/tests/positions.rs` (`a_vacant_seat_cannot_decide` :413, `the_scope_and_cycle_refusals_reach_the_wire` :495); `crates/store/tests/position_graph.rs::the_parentage_cannot_form_a_cycle` :247; `crates/api/tests/position.rs` | recorded; live-Postgres forward-only apply (§9) to record |
| **U2** | the resolver at `precheck`; `positions.escalate_for`; `implementer_id` reframed | #1136, PR #1164, `793e7c9e4` | — | `crates/actions/tests/positions.rs` asserts `409 authority_escalation_denied` :824–825 and `a_vacant_seat_cannot_decide_on_the_escalation_path` :842; resolver documented in `crates/actions/src/authority.rs` | recorded at the action surface; the §9 "through HTTP" clause to record |
| **U3** | `raci_assignment`, `raci.matrix` | #1141, merged in integration PR #1150, `20262412a` (the branch carried RACI with two other units) | `0121_organisation_raci.sql`; ledger `(121, "organisation raci")` at `crates/store/src/migrate.rs:505–509` | `crates/actions/tests/raci.rs` (`a_second_accountable_is_refused` :274, `a_responsible_without_an_accountable_is_refused` :288, `one_holder_as_accountable_and_responsible_is_refused` :299, `the_implementer_cannot_be_the_accountable` :429); `crates/store/tests/raci_graph.rs` :183, :214, :274, :304 | recorded (three separate refusal scenarios); pass to record |
| **U4** | `0122`: `collaboration_request`, `message_thread`, the `message` seat-addressing columns; the three queues | #1169, PR #1294, `04bb6f531` (2026-12-02) | `0122_collaboration.sql`; ledger `(122, "collaboration")` at `crates/store/src/migrate.rs:510–511` | `crates/actions/tests/collaboration.rs::a_request_to_a_vacant_seat_is_refused_and_writes_nothing` :279; `crates/actions/tests/messages.rs` (`messages_refuse_a_vacant_seat_a_bad_subject_and_a_bad_resolution` :321; "No note moved the card: same lane, same assignee, same version" :309); `crates/store/tests/collaboration_graph.rs` :277, :338 | recorded; pass to record |
| **U5** | the three `apps/web` destinations and the walk's Organisation routes | #1182, PR #1323, `577580027` (2026-12-03) | — | `apps/web/e2e/org-chart.spec.ts`, `apps/web/e2e/organisation.spec.ts`, `apps/web/e2e/positions.spec.ts`, `apps/web/e2e/raci.spec.ts`; walk: `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` (4 tests), `apps/walk/e2e/portfolio-organisation/raci.spec.ts` (3 tests), `apps/walk/e2e/portfolio-organisation/seat.spec.ts` (2 tests) | walk proof recorded in `docs/evidence/t20/walk/receipt.json` (9/9 passed at `f40b53d513`); `apps/web` specs recorded, Playwright run to record (#3142) |
| **U6** | registration and the acceptance | #1183, PR #1353, `c9f052929` (2026-12-03) | — | `apps/server/tests/organisation_loop.rs` (new, 231 lines); `docs/plans/T12/evidence.md` §"T20 re-run — the loop's benefits name their accountable seat" :41; seed row asserted by `scripts/ci/tests/t20_model_source.sh` | recorded (T12's evidence carries the re-run); tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) |
| **U7** | the sole-holder seat rule; `benefits.accountable_seat` | #1194, PR #1309, `86adde91bf` (2026-12-02) | — | `crates/actions/tests/benefits_accountability.rs` (`the_raci_accountable_wins` :229, `the_programmes_accountable_serves_a_project_with_none` :267, `a_resolved_vacant_accountable_seat_is_refused` :440, `a_resolved_vacant_chain_seat_is_refused` :455); `crates/actions/tests/approval_policies.rs::the_sole_holder_waiver_round_trip` :971; `crates/actions/tests/development_project.rs::the_sole_holder_implementer_decides_its_own_merge_gate` :822; `crates/api/tests/pm_self_approval.rs::the_sole_holder_decides_its_own_charter_gate` :331 | recorded; pass to record |

## Migration evidence

| Migration | File | Ledger row | Unit | Status |
|---|---|---|---|---|
| 0119 positions | `migrations/0119_organisation_position.sql` | `(119, "organisation position")`, `crates/store/src/migrate.rs:497–500` | U1 #1130 | recorded in the ledger; application on the live Postgres to record |
| 0121 RACI | `migrations/0121_organisation_raci.sql` | `(121, "organisation raci")`, `crates/store/src/migrate.rs:505–509` | U3 #1141 | recorded in the ledger; application on the live Postgres to record |
| 0122 collaboration | `migrations/0122_collaboration.sql` | `(122, "collaboration")`, `crates/store/src/migrate.rs:510–511` | U4 #1169 | recorded in the ledger; application on the live Postgres to record |

The working note that called 0122 "reserved" no longer holds: the file, the ledger row and U4's merged
store module (`crates/store/src/collaboration.rs`) are all present. The plan §9 gate — U1's migration
applied forward-only on real Postgres — has no captured artefact; there is no `docs/evidence/t20/`.

## Model-manifest evidence (#1576)

Issue #1576 merged via PR #1582, commit `ce953505b` (2026-12-04), carrying `557531dbb`, `129172e18`
and `068d549be`:

- `557531dbb` corrected 27 manifests' citations (33 citations of `docs/plans/asset-authoring.md` and
  t13's two `docs/design/data/architecture.json` citations); the commit records
  `scripts/ci/tests/architecture_sources.sh` measuring 431 path citations resolving. It also made
  `scripts/model-artefacts.py` refuse a `.bpmn` source in a manifest's `processes` list (the list
  names the binding JSON; the binding's `xml` names the source) with a self-test fixture.
- `129172e18` added the acceptance bindings, including `scripts/ci/tests/t20_model_source.sh`, which
  asserts T20 is active in `seed/programme.json`, at tranche 10, with `architecture-artifact` and
  `architecture-design` among its expected outputs, and asserts the plan carries §12.
- `068d549be` wired the citation checks into `.github/workflows/ci-public.yml`.

What #1576 recorded was a **determination**; the manifest and the live rows have since landed. The
live T20 row `01a249bc-6380-7de8-bf09-8367397aa880` exists, `active`, programme stage `capability`,
ADM phase G (created 2026-12-06T05:03:21Z), and `docs/architecture/t20/` carries the manifest and
pack since commit `2ac7cc9dfb` (#1838, 2026-12-07): `manifest.json` (`model-artefacts/v1`,
`project_key` T20, `project_id` `01a249bc-6380-7de8-bf09-8367397aa880`),
`models/a_psa.archimate.json`, `models/b_hld.archimate.json`,
`artefacts/solution_concept.json` and `artefacts/business_capability_map.json`. The live record
carries seven approved T20 `architecture_artifact` rows, traced in
`docs/plans/T20/architecture-design.md:85-94`, with current approved heads
`01a25c4c-6bc8-726a-97b5-b61a04d6fee3` (T20 — Command structure solution concept) and
`01a25c4f-b1ca-7c89-9b89-19137b4afb59` (T20 — Command structure capability map). The artefact rows
and the manifest exist; `scripts/ci/tests/t20_model_source.sh` asserts the manifest's `project_key`
T20 and `project_id`, and plan §12 records the live row and the manifest.

## Gate evidence per plan §9

| §9 gate | Unit | What proves it | Evidence in the tree | Status |
|---|---|---|---|---|
| U1's migration applied forward-only on real Postgres | U1 | the deployed database carries 0119, applied forward | `0119_organisation_position.sql` + ledger row | to record |
| U2's refusal proved through HTTP, not a unit call | U2 | `409 authority_escalation_denied` at the HTTP surface | assertion at `crates/actions/tests/positions.rs:824–825`; transport not confirmed | to record |
| U3's three refusals are three separate scenarios | U3 | `accountable_exists`, `responsible_required`, `dual_control_same_holder` each its own scenario | three test functions in `crates/actions/tests/raci.rs` (:274, :288, :299) and `crates/store/tests/raci_graph.rs` | recorded as scenarios; pass to record |
| U4 proves a note cannot move a card | U4 | the card's lane, assignee and version are unchanged after the note | `crates/actions/tests/messages.rs:309` ("No note moved the card") | recorded; pass to record |
| U5 proves the destinations with Playwright | U5 | the walk executes `/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id` and the view-preset rule (9 tests; seat empty/error are exact NOT-RUN gaps in the receipt) | walk: `docs/evidence/t20/walk/receipt.json` — `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` (4 tests), `apps/walk/e2e/portfolio-organisation/raci.spec.ts` (3 tests), `apps/walk/e2e/portfolio-organisation/seat.spec.ts` (2 tests), 9/9 passed at `f40b53d513`; web: `apps/web/e2e/{org-chart,organisation,positions,raci}.spec.ts` | walk proof recorded; `apps/web` specs recorded, run to record (#3142) |
| U6 records T12's re-run in the tranche review | U6 | the re-run names the accountable seat per benefit | `docs/plans/T12/evidence.md` §T20 re-run :41, merged in #1353; tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) | recorded — tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) |

U7's own acceptance (plan §8) is likewise recorded only as scenario locations: the sole-holder
R/A pair, the unchanged `422 dual_control_same_holder` for one seat as both letters, the RACI-`A` /
change-chain-`approve` resolution, and the `409 position_vacant` / `409 no_authority_in_chain`
refusals are covered by `crates/actions/tests/benefits_accountability.rs` and the U3 RACI tests. The
pass is to record.

## What evidence is still missing for closure

1. **No live gate.** `docs/evidence/t20/walk/receipt.json` carries the walk proof, but there is no
   equivalent of T19's `scripts/t19-live-gate-check.py`, and no deployed-build probe or live record
   read-back was taken.
2. **Other executed results.** The walk proof is recorded; no cargo suite or CI conclusion was
   captured by this preparation, and every other "pass" in this register is to record.
3. **No live-Postgres evidence** that 0119, 0121 and 0122 were applied forward-only on the deployed
   database.
4. **U2's HTTP clause** is unconfirmed: the refusal is asserted at the action surface, not verified
   as an HTTP-transport proof.
5. **U5's `apps/web` Playwright execution.** The walk half is recorded in
   `docs/evidence/t20/walk/receipt.json`: 9/9 passed at `f40b53d513` for
   `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` (4 tests),
   `apps/walk/e2e/portfolio-organisation/raci.spec.ts` (3 tests) and
   `apps/walk/e2e/portfolio-organisation/seat.spec.ts` (2 tests), including the view-preset
   assertion; the four `apps/web` specs are recorded and their run is to record (#3142).
6. **U6's tranche-review copy** of the T12 re-run is recorded: tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured).
7. **The rest of the T20 artefact set** named in `docs/plans/T20/artifact-register.md` — the BDD pack
   (stories, Gherkin, DoR, DoD), the Phase-G compliance review, the closure review, the live
   contracts and board decisions, and the typed artefact ids and links — is to author or to record in
   the delivery session. This document fills T20-A1 only.

## Verification

Commands the delivery session must run and capture; none was run by this preparation. Rust suites go
through the estate's sanctioned route (`preflight.yml` or `cargo-guard.py`), never a bare local
compiling command.

```bash
cargo test -p conveyor-store --test position_graph
cargo test -p conveyor-actions --test positions
cargo test -p conveyor-actions --test raci
cargo test -p conveyor-store --test raci_graph
cargo test -p conveyor-actions --test collaboration
cargo test -p conveyor-actions --test messages
cargo test -p conveyor-store --test collaboration_graph
cargo test -p conveyor-actions --test benefits_accountability
cargo test -p conveyor-actions --test approval_policies
cargo test -p conveyor-actions --test development_project
cargo test -p conveyor-api --test pm_self_approval
cargo test -p conveyor-api --test position
cargo test -p conveyor-store migrate
npx playwright test apps/web/e2e/org-chart.spec.ts apps/web/e2e/organisation.spec.ts apps/web/e2e/positions.spec.ts apps/web/e2e/raci.spec.ts
bash scripts/ci/tests/t20_model_source.sh
```

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md` (§8 build order, §9 acceptance gates, §12 model source determination)
- Artefact register: `docs/plans/T20/artifact-register.md` (this document is T20-A1)
- Issues: #1130, #1136, #1141, #1169, #1182, #1183, #1194, #1576
- Pull requests: #1133, #1164, #1150, #1294, #1323, #1353, #1309, #1582
- Migrations and ledger: `migrations/0119_organisation_position.sql`, `migrations/0121_organisation_raci.sql`, `migrations/0122_collaboration.sql`; `crates/store/src/migrate.rs`
- Unit tests: `crates/actions/tests/{positions,raci,collaboration,messages,benefits_accountability,approval_policies,development_project}.rs`; `crates/store/tests/{position_graph,raci_graph,collaboration_graph}.rs`; `crates/api/tests/{position,pm_self_approval}.rs`; `apps/server/tests/organisation_loop.rs`
- Web specs: `apps/web/e2e/{org-chart,organisation,positions,raci}.spec.ts`
- Model source: plan §12; `scripts/ci/tests/t20_model_source.sh`, `scripts/ci/tests/architecture_sources.sh`, `scripts/model-artefacts.py`
- T12 re-run: `docs/plans/T12/evidence.md` §"T20 re-run — the loop's benefits name their accountable seat"
- Evidence tree: none exists — `find docs/evidence -maxdepth 2 -iname '*t20*'` returned nothing on 2026-12-07
