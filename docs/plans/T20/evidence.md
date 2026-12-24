---
document: T20/evidence
version: 2
status: published
project: T20
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-12-21
artifact_kind: evidence
phase: G
plateau: capability
---

# T20 — Org charts, the chain of command and RACI: implementation evidence

## Claim

This is the evidence register for T20 (artefact T20-A1 in `docs/plans/T20/artifact-register.md`).
It was completed on 2026-12-21 (issue #3142) from executed runs and live read-backs at the
delivery head `2aaaf2dd37a1053a04ed87af047cb2b6f2887920`; the receipts are under
`docs/evidence/t20/closure/`.

Three status words are used in this exact sense:

- **recorded** — the named commit is an ancestor of `origin/main`, or the named file, migration
  ledger row, test function or spec exists in the tree and was read by this session.
- **passed / executed** — the named command was executed at the head or the named immutable CI run
  was verified to have executed it green; the receipt is under `docs/evidence/t20/closure/`.
- **NOT-RUN** — the check did not execute in this unit; the exact reason and its open carrier are
  stated beside it.

Measurement provenance: source at delivery head `2aaaf2dd37a1053a04ed87af047cb2b6f2887920`
(slice `slice/spec-v2-wave2/3142-t20`, lane head `214200a300`); live database read back through the
sanctioned SSH tunnel; live project/documents/reviews read back through the deployed engine; web
proof run in `apps/web` under the machine-wide browser lease; acceptance suites executed at the
head against the materialised snapshot `origin/design-pack-live@b0644595` (manifest `git_sha`
`e78c8420f0bb5b77ac24e4b775b0c00302233699`). Rust compilation is withheld on m4 (owner direction
2026-11-20): the Rust behavioural groups are verified against the immutable CI runs
`48882598377@ec45089f26a8976f44f360115423396183dba640` and
`48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445`.

## Unit evidence

The plan's §8 build-order text was reconciled to the measured record by #3192 (2026-12-21): the
earlier 2026-11-30 measurement (`main@831e63929`) had U4 "claimed" and U7 "sequenced", while both
merged on 2026-12-02. The table below is the measured state and the executed result.

| Unit | Scope (plan §8) | Issue / PR / merged commit | Migration | Scenario evidence in the tree | Status (executed result at the head) |
|---|---|---|---|---|---|
| **U1** | `position`, `position_authority`, `position_delegation`; the two chains; `chain_of_command` | #1130, PR #1133, `83651b379` | `0119_organisation_position.sql`; ledger `(119, "organisation position")` at `crates/store/src/migrate.rs:537` | `crates/actions/tests/positions.rs` (`a_vacant_seat_cannot_decide` :413, `the_scope_and_cycle_refusals_reach_the_wire` :495); `crates/store/tests/position_graph.rs::the_parentage_cannot_form_a_cycle` :247; `crates/api/tests/position.rs` | **PASS** — live read-back: `_sqlx_migrations` 119 `success=t` (installed 2026-12-01); `position`, `position_authority`, `position_delegation` exist with FORCE RLS (`docs/evidence/t20/closure/live-postgres-readback.md`); refusal tests pass in CI runs `48882598377@ec45089f26…` and `48889346712@d567247f98…` (7523/7523) |
| **U2** | the resolver at `precheck`; `positions.escalate_for`; `implementer_id` reframed | #1136, PR #1164, `793e7c9e4` | — | `crates/actions/tests/positions.rs` asserts `409 authority_escalation_denied` :824–825 and `a_vacant_seat_cannot_decide_on_the_escalation_path` :842; resolver in `crates/actions/src/authority.rs` | **PASS** — refusal proved through HTTP at the head: `POST /api/actions/authority.grant/invocations` → HTTP 409 `authority_escalation_denied` (request `01a2972a-efb9-70c2-8fb0-d9ce65578a8c`; `authority.list` empty after the refusal; `docs/evidence/t20/closure/u2-http-refusal.json`); `t20_behavioural.sh escalation` verified against the CI runs (`acceptance-suites.json`) |
| **U3** | `raci_assignment`, `raci.matrix` | #1141, merged in integration PR #1150, `20262412a` | `0121_organisation_raci.sql`; ledger `(121, "organisation raci")` at `crates/store/src/migrate.rs:546` | `crates/actions/tests/raci.rs` (`a_second_accountable_is_refused` :274, `a_responsible_without_an_accountable_is_refused` :288, `one_holder_as_accountable_and_responsible_is_refused` :299, `the_implementer_cannot_be_the_accountable` :429); `crates/store/tests/raci_graph.rs` :183, :214, :274, :304 | **PASS** — three separate refusal scenarios pass in CI runs `48882598377@ec45089f26…` and `48889346712@d567247f98…` (7523/7523); behavioural groups `one-accountable` and `sole-holder` verified via `t20_behavioural.sh` (`acceptance-suites.json`) |
| **U4** | `0122`: `collaboration_request`, `message_thread`, the `message` seat-addressing columns; the three queues | #1169, PR #1294, `04bb6f531` (2026-12-02) | `0122_collaboration.sql`; ledger `(122, "collaboration")` at `crates/store/src/migrate.rs:548` | `crates/actions/tests/collaboration.rs::a_request_to_a_vacant_seat_is_refused_and_writes_nothing` :279; `crates/actions/tests/messages.rs` (`messages_refuse_a_vacant_seat_a_bad_subject_and_a_bad_resolution` :321; "No note moved the card: same lane, same assignee, same version" :309); `crates/store/tests/collaboration_graph.rs` :277, :338 | **PASS** — migration 0122 applied live (`collaboration_request`, `message_thread`, `message` columns `from_position_id`, `to_position_id`, `thread_id`, `intent`; FORCE RLS; `live-postgres-readback.md`); U4 tests pass in CI merge-group run `48889346712@d567247f98…` (7523/7523); queue/working-set UI proven by `positions.spec.ts` in Playwright run `t20-web-3142-20261221T055359Z` |
| **U5** | the three `apps/web` destinations and the walk's Organisation routes | #1182, PR #1323, `577580027` (2026-12-03) | — | `apps/web/e2e/org-chart.spec.ts` (5), `organisation.spec.ts` (9), `positions.spec.ts` (4), `raci.spec.ts` (4) — 22 tests; walk: `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` (4 tests), `raci.spec.ts` (3 tests), `seat.spec.ts` (2 tests) | **PASS** — the four `apps/web` specs executed at the head: 22/22 passed, 0 failed, 0 skipped (`docs/evidence/t20/closure/playwright-run.json`, `playwright-junit.xml`). The walk proof is recorded in `docs/evidence/t20/walk/receipt.json` (9/9 passed at `f40b53d513` for the three walk specs, including the view-preset assertion). #3191 landed the walk proof; the earlier NOT-RUN state is superseded. |
| **U6** | registration and the acceptance | #1183, PR #1353, `c9f052929` (2026-12-03) | — | `apps/server/tests/organisation_loop.rs` (new, 231 lines); `docs/plans/T12/evidence.md` §"T20 re-run — the loop's benefits name their accountable seat" :41; seed row asserted by `scripts/ci/tests/t20_model_source.sh` | **PASS** — recorded in the tranche review via #3242 (issue #3193): tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured); T12 re-run also in `docs/plans/T12/evidence.md` :41–60; `t20_model_source.sh` and `t20_delivery.sh` pass at the head (`acceptance-suites.json`) |
| **U7** | the sole-holder seat rule; `benefits.accountable_seat` | #1194, PR #1309, `86adde91bf` (2026-12-02) | — | `crates/actions/tests/benefits_accountability.rs` (`the_raci_accountable_wins` :229, `the_programmes_accountable_serves_a_project_with_none` :267, `a_resolved_vacant_accountable_seat_is_refused` :440, `a_resolved_vacant_chain_seat_is_refused` :455); `crates/actions/tests/approval_policies.rs::the_sole_holder_waiver_round_trip` :971; `crates/actions/tests/development_project.rs::the_sole_holder_implementer_decides_its_own_merge_gate` :822; `crates/api/tests/pm_self_approval.rs::the_sole_holder_decides_its_own_charter_gate` :331 | **PASS** — `benefits_accountability.rs`, `approval_policies.rs`, `development_project.rs`, `pm_self_approval.rs` pass in CI runs `48882598377@ec45089f26…` and `48889346712@d567247f98…`; behavioural groups `sole-holder` and `benefit-accountable-seat` verified via `t20_behavioural.sh` (`acceptance-suites.json`) |

## Migration evidence

| Migration | File | Ledger row | Unit | Status |
|---|---|---|---|---|
| 0119 positions | `migrations/0119_organisation_position.sql` | `(119, "organisation position")`, `crates/store/src/migrate.rs:537` | U1 #1130 | **PASS** — live read-back: applied forward-only, `success=t`, installed 2026-12-01; tables `position`, `position_authority`, `position_delegation` with FORCE RLS (`docs/evidence/t20/closure/live-postgres-readback.md`) |
| 0121 RACI | `migrations/0121_organisation_raci.sql` | `(121, "organisation raci")`, `crates/store/src/migrate.rs:546` | U3 #1141 | **PASS** — live read-back: applied forward-only, `success=t`, installed 2026-12-01; `raci_assignment` with FORCE RLS (`live-postgres-readback.md`) |
| 0122 collaboration | `migrations/0122_collaboration.sql` | `(122, "collaboration")`, `crates/store/src/migrate.rs:548` | U4 #1169 | **PASS** — live read-back: applied forward-only, `success=t`, installed 2026-12-02; `collaboration_request`, `message_thread` and the four `message` seat-addressing columns with FORCE RLS (`live-postgres-readback.md`) |

The working note that called 0122 "reserved" no longer holds: the file, the ledger row and U4's
merged store module (`crates/store/src/collaboration.rs`) are all present, and the live read-back
above proves all three migrations applied forward-only on the live primary (ledger max version 233,
228 applied; later migrations add columns to `position` and never recreate the T20 tables).

## Model-manifest evidence (#1576)

Issue #1576 merged via PR #1582, commit `ce953505b` (2026-12-04), carrying `557531dbb`, `129172e18`
and `068d549be`:

- `557531dbb` corrected 27 manifests' citations; `scripts/ci/tests/architecture_sources.sh`
  measured 431 path citations resolving, and `scripts/model-artefacts.py` refuses a `.bpmn` source
  in a manifest's `processes` list with a self-test fixture.
- `129172e18` added `scripts/ci/tests/t20_model_source.sh` (asserts T20 active in
  `seed/programme.json` at tranche 10 with `architecture-artifact` and `architecture-design`
  among its expected outputs, and that the plan carries §12); `068d549be` wired the citation
  checks into `.github/workflows/ci-public.yml`.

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
T20 and `project_id`, and plan §12 records the live row and the manifest. `t20_artefact_pack.sh`
and `t20_design_doc.sh` pass at the head against the snapshot (`acceptance-suites.json`).

## Gate evidence per plan §9

| §9 gate | Unit | What proves it | Evidence in the tree | Status |
|---|---|---|---|---|
| U1's migration applied forward-only on real Postgres | U1 | the deployed database carries 0119, applied forward | `0119_organisation_position.sql`; live query/result in `docs/evidence/t20/closure/live-postgres-readback.md` | **PASS** — `_sqlx_migrations` 119 `success=t`; table/column read-back live with FORCE RLS |
| U2's refusal proved through HTTP, not a unit call | U2 | `409 authority_escalation_denied` at the HTTP surface | executed `POST /api/actions/authority.grant/invocations` at head; receipt `docs/evidence/t20/closure/u2-http-refusal.json` | **PASS** — HTTP 409 `authority_escalation_denied`, request `01a2972a-efb9-70c2-8fb0-d9ce65578a8c`; no authority row written |
| U3's three refusals are three separate scenarios | U3 | `accountable_exists`, `responsible_required`, `dual_control_same_holder` each its own scenario | `crates/actions/tests/raci.rs` (:274, :288, :299) and `crates/store/tests/raci_graph.rs`; CI runs `48889346712@d567247f98…` / `48882598377@ec45089f26…` | **PASS** — three distinct scenarios pass in the CI runs; `t20_behavioural.sh one-accountable` exits 0 (`acceptance-suites.json`) |
| U4 proves a note cannot move a card | U4 | the card's lane, assignee and version are unchanged after the note | `crates/actions/tests/messages.rs:309`; CI run `48889346712@d567247f98…` | **PASS** — `messages.rs` test suite passes in the CI run (7523/7523); 0122 schema read back live |
| U5 proves the destinations with Playwright | U5 | the walk executes `/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id` and the view-preset rule (9 tests; seat empty/error are exact NOT-RUN gaps in the receipt); the four `apps/web` specs assert empty, error, happy and one refusal | walk: `docs/evidence/t20/walk/receipt.json` — `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` (4 tests), `apps/walk/e2e/portfolio-organisation/raci.spec.ts` (3 tests), `apps/walk/e2e/portfolio-organisation/seat.spec.ts` (2 tests), 9/9 passed at `f40b53d513` (#3191); web: `docs/evidence/t20/closure/playwright-run.json`, Playwright run `t20-web-3142-20261221T055359Z`, 22/22 passed | **PASS** — walk 9/9 recorded; `apps/web` 22/22 executed |
| U6 records T12's re-run in the tranche review | U6 | the re-run names the accountable seat per benefit | `docs/plans/T12/evidence.md` §T20 re-run :41, merged in #1353; tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) | **PASS** — recorded in the tranche review via #3242 (issue #3193): tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured); seed check passed at head |

U7's own acceptance (plan §8) is proved by executed evidence: the sole-holder R/A pair, the
unchanged `422 dual_control_same_holder` for one seat as both letters, the RACI-`A` /
change-chain-`approve` resolution, and the `409 position_vacant` / `409 no_authority_in_chain`
refusals are covered by `crates/actions/tests/benefits_accountability.rs` and the U3 RACI tests,
passing in the CI runs above; the `sole-holder` and `benefit-accountable-seat` behavioural groups
verified green (`acceptance-suites.json`).

The executed acceptance record is `docs/evidence/rework/T20.json` (verdict green, 12 checks,
snapshot `e78c8420f0bb5b77ac24e4b775b0c00302233699`); the 20 executed suite commands are in
`docs/evidence/t20/closure/acceptance-suites.json` and `.md`.

## What evidence is still missing for closure

No executed evidence is missing for the T20 gate, U1–U4, U7 or U5: the live read-backs, executed
suites and both Playwright halves are recorded under `docs/evidence/t20/closure/` and
`docs/evidence/t20/walk/`. The remaining items are not missing proof of delivered units; they are
the closure conditions the closure review carries:

1. **Benefit realisation stays unmeasured by design** — no baseline, target, measurement date or
   realisation claim is invented here.
2. **Record reconciliation landed** — the plan §8/§12, seed `meta.issues`, T20→B7 benefit link and
   model-manifest wording reconciliation was delivered by #3192 and is recorded above.
3. **Live project state** — the row stays `active`; the 2026-12-23 reconciliation (issue #3479)
   records the 2026-12-21 closure-review open items discharged with closed carriers (#3191 walk
   proof, #3192 record reconciliation, #3193 tranche-review copy via #3242), and closure is
   carried by the open tranche rollup #1256 and the owner.
4. **Executed-evidence status** — no executed evidence is missing for the T20 gate, U1–U4, U7 or
   the four `apps/web` U5 specs; those results are recorded in `docs/evidence/t20/closure/`.
5. **U5's walk and `apps/web` Playwright execution.** The walk proof is recorded in
   `docs/evidence/t20/walk/receipt.json`: 9/9 passed at `f40b53d513` for
   `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` (4 tests),
   `apps/walk/e2e/portfolio-organisation/raci.spec.ts` (3 tests) and
   `apps/walk/e2e/portfolio-organisation/seat.spec.ts` (2 tests), including the view-preset
   assertion; the four `apps/web` specs executed at the delivery head and passed 22/22
   (`docs/evidence/t20/closure/playwright-run.json`).
6. **U6's tranche-review copy** — recorded on `origin/main` via #3242 (issue #3193) and no longer an open item: tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured).

## Verification

Commands executed at the delivery head (2026-12-21; full outputs in
`docs/evidence/t20/closure/acceptance-suites.json` and `.md`):

```bash
python3 -I scripts/check-t20-chain-gate.py --self-test
bash scripts/ci/tests/t20_delivery.sh
bash scripts/ci/tests/t20_model_source.sh
bash scripts/ci/tests/t20_artefact_pack.sh
REQUIRE_PACK=1 bash scripts/ci/tests/t20_design_doc.sh
bash scripts/ci/tests/t20_live_evidence.sh
T20_CI_EVIDENCE='48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445' bash scripts/ci/tests/t20_behavioural.sh chart-projections
T20_CI_EVIDENCE='48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445' bash scripts/ci/tests/t20_behavioural.sh escalation
T20_CI_EVIDENCE='48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445' bash scripts/ci/tests/t20_behavioural.sh one-accountable
T20_CI_EVIDENCE='48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445' bash scripts/ci/tests/t20_behavioural.sh sole-holder
T20_CI_EVIDENCE='48882598377@ec45089f26a8976f44f360115423396183dba640 48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445' bash scripts/ci/tests/t20_behavioural.sh benefit-accountable-seat
bash scripts/ci/tests/t20_acceptance_gate.sh manifest
bash scripts/ci/tests/t20_acceptance_gate.sh self-test
bash scripts/ci/tests/t20_acceptance_gate.sh live-bindings
bash scripts/ci/tests/t20_acceptance_gate.sh record
bash scripts/ci/tests/t20_acceptance_gate.sh group chart-projections
bash scripts/ci/tests/t20_acceptance_gate.sh group escalation
bash scripts/ci/tests/t20_acceptance_gate.sh group one-accountable
bash scripts/ci/tests/t20_acceptance_gate.sh group sole-holder
bash scripts/ci/tests/t20_acceptance_gate.sh group benefit-accountable-seat
```

All 20 commands exited 0. Additional executed proofs:

- **Playwright web proof** (browser lease held): run `t20-web-3142-20261221T055359Z` at the head —
  `npx playwright test e2e/org-chart.spec.ts e2e/organisation.spec.ts e2e/positions.spec.ts e2e/raci.spec.ts --reporter=list,junit` →
  22 passed, 0 failed, 0 skipped, exit 0 (`docs/evidence/t20/closure/playwright-run.json`).
- **Live Postgres read-back** (SSH tunnel, tenant GUC set, read-only) →
  `docs/evidence/t20/closure/live-postgres-readback.md` / `.out`.
- **U2 HTTP refusal** — `POST /api/actions/authority.grant/invocations` on the head app →
  HTTP 409 `authority_escalation_denied` (`docs/evidence/t20/closure/u2-http-refusal.json`).
- **Rust test suites** — verified through the immutable CI runs
  `48882598377@ec45089f26a8976f44f360115423396183dba640` and
  `48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445` (merge-group summary 7523/7523 passed);
  local Rust compilation is withheld on m4, so `t20_behavioural.sh` was run with
  `T20_CI_EVIDENCE` (all five groups exit 0).

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md` (§8 build order, §9 acceptance gates, §12 model source determination)
- Artefact register: `docs/plans/T20/artifact-register.md` (this document is T20-A1)
- Issues: #1130, #1136, #1141, #1169, #1182, #1183, #1194, #1576, #3142, #3191, #3192, #3193, #1256
- Pull requests: #1133, #1164, #1150, #1294, #1323, #1353, #1309, #1582
- Migrations and ledger: `migrations/0119_organisation_position.sql`, `migrations/0121_organisation_raci.sql`, `migrations/0122_collaboration.sql`; `crates/store/src/migrate.rs`
- Unit tests: `crates/actions/tests/{positions,raci,collaboration,messages,benefits_accountability,approval_policies,development_project}.rs`; `crates/store/tests/{position_graph,raci_graph,collaboration_graph}.rs`; `crates/api/tests/{position,pm_self_approval}.rs`; `apps/server/tests/organisation_loop.rs`
- Web specs: `apps/web/e2e/{org-chart,organisation,positions,raci}.spec.ts`
- Model source: `docs/architecture/t20/`; `scripts/ci/tests/t20_model_source.sh`, `scripts/ci/tests/architecture_sources.sh`, `scripts/model-artefacts.py`
- T12 re-run: `docs/plans/T12/evidence.md` §"T20 re-run — the loop's benefits name their accountable seat"
- Evidence tree: `docs/evidence/t20/closure/` — Playwright receipt, live Postgres read-back, acceptance suites, U2 HTTP refusal, live record read-backs, closure and compliance review acts
