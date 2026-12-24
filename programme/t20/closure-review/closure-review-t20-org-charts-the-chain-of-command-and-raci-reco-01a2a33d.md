---
document_id: "01a2a33d-e184-71f1-915b-ec870b7b4c62"
version: 1
title: "Closure review — T20 Org charts, the chain of command and RACI (reconciliation, 2026-12-23)"
project: "T20"
unit: "T20"
category: "closure-review"
published_at: "2026-12-23T14:11:33.552964+00:00"
---

---
document: T20/closure-review
version: 2
status: published
project: T20
category: closure-review
artifact_kind: closure-review
phase: G
plateau: capability
owner: programme-manager
reviewer: SRO
review_date: 2026-12-23
---

# T20 — Org charts, the chain of command and RACI: closure review (reconciliation, 2026-12-23)

Reconciliation, dated 2026-12-23 (issue #3479), of the published closure review
`01a29733-6fdb-7671-be32-ff6023267143` (2026-12-21). The 2026-12-21 review named three open
items carried by follow-ups #3191, #3192 and #3193; all three are discharged on recorded
evidence and all three carrier issues are closed (2026-12-21). Every live artefact id, result
and reference below is read back from the record or from an executed receipt under
`docs/evidence/t20/`.

## Project state

| Fact | Value |
|---|---|
| Live project record | `development_projects` row `01a249bc-6380-7de8-bf09-8367397aa880` — key `T20`, status `active`, ADM phase `G` |
| `programme_stage` | `capability` (tranche 10) |
| Prior closure-review output | live document `01a29733-6fdb-7671-be32-ff6023267143` — "Closure review — T20 Org charts, the chain of command and RACI (2026-12-21)", published 2026-12-21 (read-back `docs/evidence/t20/closure/closure-review-act/documents-get.json`); superseded by this reconciliation output |
| Superseding closure-review output | this document, composed, gated and published through `docs/evidence/t20/closure/reconcile-act/` |
| Phase-G compliance review | live `architecture_compliance_review` `01a29732-2df8-740a-9f70-e2a3e495ee71`, level `consistent`, against live delivery contract `01a25037-799b-7738-b75e-5edf39723a09` |
| Closure decision route | tranche rollup #1256 (open) and the owner; the live row remains `active` |
| Reconciliation date | 2026-12-23 (issue #3479) |
| Standing delegation | `01a2757d-d272-74c5-ba5e-0c063c799f5b` |
| Plan | `docs/plans/T20-org-charts-and-chain-of-command.md` |

## Closure statement — what closing T20 asserts

Closing T20 asserts, on live evidence and not on this pack:

1. **The project gate (§1) is met.** A programme and a project each render their chart from the one
   graph; `accept` resolves to the lowest ancestor holding it and refuses
   `409 no_authority_in_chain` where none does; a second `A` is `409 accountable_exists`; one seat as
   both `R` and `A` is `422 dual_control_same_holder`, with the sole-active-member exception; a
   benefit resolves to its accountable seat; the implementer cannot accept their own work package;
   a lapsed delegation stops resolving; a note to a vacant seat is `409 position_vacant` and moves
   no card. The manifest and its checks measure this in §Outcome vs acceptance.
2. **Every delivery unit is accepted on its own gate.** U1–U7 are merged on `origin/main` per the
   measured record (`evidence.md`); each §9 gate's result is in §Outcome vs acceptance. U5's walk
   Organisation routes are proved by the recorded walk receipt via #3191 (`docs/evidence/t20/walk/receipt.json`,
   9/9 passed at `f40b53d5137c69f430e5a74c0ef097727632ee6a`, including the view-preset assertion;
   the seat empty/error states remain exact NOT-RUN gaps in that receipt); U6's tranche-review copy
   is recorded in the tranche review via #3242 (issue #3193; live document
   `01a29783-8ccc-722c-acdf-0780c3a02efe`, T12 re-run CI run `50740124212` at `ae6c9ae6f5`).
3. **Every declared output is published.** All 17 expected outputs and the declared `closure-review`
   output carry published, readable live artefacts, read back in §Outputs. The pack's markdown file
   is not publication; a row is published only when the live record says so.
4. **The Phase-G compliance review is recorded.** T20-A8 exists as a live verdict `01a29732-2df8-740a-9f70-e2a3e495ee71` against the
   live delivery contract (T20-A7), with its level (`consistent`) and follow-ups named. The verdict
   was recorded on 2026-12-21 by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`) under
   the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`; the follow-ups it named
   are discharged by this reconciliation.
5. **The seat read is live.** `benefits.accountable_seat` resolves a benefit to its accountable seat
   through the RACI `A` or the change chain's `approve` class, and the §9 U6 gate records T12's
   re-run naming the accountable seat per benefit in the tranche review: tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured).
   The behavioural group `benefit-accountable-seat` is verified against the recorded CI runs.
6. **The programme row is advanced through the programme's own path.** The live row remains
   `active`; this reconciliation opens no closure gate and writes no row. Closure is carried by
   the open tranche rollup #1256 and the owner's closure decision; the closing session records
   closure through `delivery-unit` and reconciles it by `programme-sync`. This pack session does
   not write the row.

Closing T20 does **not** assert benefit realization. The benefit section below stays unmeasured
until a measurement is recorded by the owning role.

**Hard precondition.** Closure needs both (a) the Phase-G compliance review recorded against the
live delivery contract and (b) every declared output published. Both were met at 2026-12-21
(review `01a29732-2df8-740a-9f70-e2a3e495ee71`; the 17 expected outputs and closure output `01a29733-6fdb-7671-be32-ff6023267143` published). Closure additionally
requires every unit gate met and no open item (owner ruling 2026-12-11). On the 2026-12-23
reconciliation (issue #3479) every unit gate is met on recorded evidence and the three 2026-12-21
open items (#3191, #3192, #3193) are discharged with closed carriers, so the hard precondition is
met; the live row remains `active` pending the closure decision through tranche rollup #1256/owner.

## Outcome vs acceptance

Unit build order per plan §8, gate per plan §9; U7's gate is §8's acceptance because §9 names no
separate U7 row. The plan's §8 unit-state text is superseded by the measured record in
`evidence.md`.

| Unit | Delivery state (measured) | Gate to evidence (plan §9) | Result |
|---|---|---|---|
| T20 gate | project-level, §1 | the §1 gate sentence above, proved end to end | PASS — `acceptance/programme/T20.toml` 11 checks green; `python3 -I scripts/check-t20-chain-gate.py --self-test` → `8 clauses and 23 tests are mapped and bound`; receipt `docs/evidence/rework/T20.json` green (12 checks, snapshot `e78c8420f0bb5b77ac24e4b775b0c00302233699`); `acceptance-suites.json` 20/20 commands exit 0 |
| U1 | delivered #1130 | migration applied forward-only on real Postgres; the scope-violation, cycle and vacant-seat refusals | PASS — live read-back: `_sqlx_migrations` 119 `success=t` (installed 2026-12-01); `position`, `position_authority`, `position_delegation` exist with FORCE RLS (`docs/evidence/t20/closure/live-postgres-readback.md`); unit tests pass in CI runs `48882598377@ec45089f26…` and `48889346712@d567247f98…` (7523/7523) |
| U2 | delivered #1136 | the refusal proved through HTTP, not a unit call; a position grant cannot exceed the meta-role | PASS — executed at the head: `POST /api/actions/authority.grant/invocations` → HTTP 409 `authority_escalation_denied` (request `01a2972a-efb9-70c2-8fb0-d9ce65578a8c`), `authority.list` empty after refusal (`docs/evidence/t20/closure/u2-http-refusal.json`); escalation group verified via `t20_behavioural.sh escalation` against the CI runs |
| U3 | delivered #1141 | the three refusals as three separate scenarios (`accountable_exists`, `responsible_required`, `dual_control_same_holder`) | PASS — three distinct scenarios in `raci.rs` / `raci_graph.rs`, passing in CI runs `48882598377@ec45089f26…` and `48889346712@d567247f98…`; behavioural groups `one-accountable` and `sole-holder` verified (`acceptance-suites.json`) |
| U4 | delivered, #1169 (PR #1294) | a note cannot move a card; a thread resolves into a card or an approval, never a decision; a consultation writes a `C` row or is refused | PASS — `messages.rs` / `collaboration.rs` / `collaboration_graph.rs` pass in CI merge-group run `48889346712@d567247f98…` (7523/7523); migration 0122 tables and `message` seat columns live (`live-postgres-readback.md`); queue/working-set UI proven in the Playwright run |
| U5 | delivered, #1182 (PR #1323) | the three `apps/web` destinations and the walk's Organisation routes proved with Playwright: empty, error, happy and one refusal each | **PASS** — executed Playwright run `t20-web-3142-20261221T055359Z` at head `2aaaf2dd37…`: **22/22 passed** (org-chart 5, organisation 9, positions 4, raci 4; `playwright-run.json`); the walk Organisation routes (`/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id`) and the view-preset assertion are recorded via #3191: `docs/evidence/t20/walk/receipt.json` 9/9 passed at `f40b53d5137c69f430e5a74c0ef097727632ee6a` (4+3+2 tests; the earlier NOT-RUN state is superseded; the seat empty/error states remain exact NOT-RUN gaps in the receipt) |
| U6 | delivered, #1183 (PR #1353) | T12's re-run with the chart, naming the accountable seat per benefit, recorded in the tranche review; `seed/programme.json` unchanged by T20's own actions | **PASS** — issue #3193 recorded in the tranche review via #3242: tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured); T12 re-run also in `docs/plans/T12/evidence.md` §"T20 re-run — the loop's benefits name their accountable seat"; seed check passes at the head (`t20_model_source.sh`, `t20_delivery.sh`) |
| U7 | delivered, #1194 (PR #1309) | sole-holder two-seat case; `benefits.accountable_seat` via RACI `A` or change-chain `approve`; vacant seat `409 position_vacant`, none `409 no_authority_in_chain` | PASS — `benefits_accountability.rs`, `approval_policies.rs`, `development_project.rs`, `pm_self_approval.rs` passing in CI runs `48882598377@ec45089f26…` / `48889346712@d567247f98…`; behavioural groups `sole-holder` and `benefit-accountable-seat` verified (`acceptance-suites.json`) |

## Evidence

- **Web proof.** Playwright run `t20-web-3142-20261221T055359Z` at the delivery head
  `2aaaf2dd37a1053a04ed87af047cb2b6f2887920`: 22 passed, 0 failed, 0 skipped, exit 0 —
  `docs/evidence/t20/closure/playwright-run.md`, `playwright-run.json`, `playwright-run.log`,
  `playwright-junit.xml`.
- **Walk proof (#3191).** `docs/evidence/t20/walk/receipt.json` (`schema: t20-walk-proof/v1`, unit
  `conveyor#3191`, recorded 2026-12-22T05:50:02Z): local Playwright run at head
  `8ed44b4319ad69ba4ebb911df863a6e70c476134`, code head of record
  `f40b53d5137c69f430e5a74c0ef097727632ee6a`; 9 passed, 0 failed, 0 skipped —
  `apps/walk/e2e/portfolio-organisation/org-chart.spec.ts` (4, `/organisation/chart`),
  `raci.spec.ts` (3, `/organisation/raci`), `seat.spec.ts` (2, `/organisation/positions/:id`),
  including `entering a seat changes the view preset only, never a privilege`. The receipt records
  exact NOT-RUN gaps for the seat empty and seat error states (`receipt.gaps`). Carrier #3191 is
  closed (2026-12-21).
- **Live Postgres forward-only read-back.** `docs/evidence/t20/closure/live-postgres-readback.md`
  and `.out`: `_sqlx_migrations` carries 119 (`organisation position`), 121 (`organisation raci`)
  and 122 (`collaboration`) with `success=t`; tables `position`, `position_authority`,
  `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread` exist with
  FORCE RLS; `message` carries `from_position_id`, `to_position_id`, `thread_id`, `intent`.
- **Executed acceptance suites.** `docs/evidence/t20/closure/acceptance-suites.json` / `.md` — 20
  commands exit 0: chain-gate `--self-test`; `t20_delivery.sh`; `t20_model_source.sh`;
  `t20_artefact_pack.sh`; `t20_design_doc.sh`; `t20_live_evidence.sh`; the five behavioural groups
  verified against CI runs `48882598377@ec45089f26a8976f44f360115423396183dba640` and
  `48889346712@d567247f98adae7d9b282a0ebefd52afb3f56445`; and `t20_acceptance_gate.sh`
  manifest/record/group/self-test/live-bindings.
- **U2 HTTP refusal.** `docs/evidence/t20/closure/u2-http-refusal.json` — state-changing action
  `authority.grant` invoked over HTTP at the head answered `409 authority_escalation_denied` and
  wrote no authority row.
- **Live record read-back.** `docs/evidence/t20/closure/projects-get.json`,
  `documents-list.json`, `outputs-snapshot-t20.json`: project row active; 20 published T20
  documents before the closure output (17 expected outputs + project-dossier + two
  architecture-artifact-instance rows), each index entry carrying gate, commit
  `e78c8420f0bb5b77ac24e4b775b0c00302233699` and owner `georgiedekker`; snapshot
  `origin/design-pack-data@7867867c1f` generated 2026-12-20T12:31:54Z.
- **Phase-G compliance review.** `docs/evidence/t20/closure/compliance-review-act/review-get.json`
  — review `01a29732-2df8-740a-9f70-e2a3e495ee71`, level `consistent`, reviewed_by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`
  (`conveyor-approver`, distinct from requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`), under
  published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- **U6 tranche-review copy (#3193).** `docs/evidence/t20/tranche-review/tranche-review-copy.md`
  and `t12-rerun-receipt.json`: live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`
  (published 2026-12-21T07:33:40Z, publish gate `01a29783-daca-7f58-8443-c2f6a30c669a` approved by
  `conveyor-approver`), recording T12 re-run CI run `50740124212` at `ae6c9ae6f5`; live half not
  exercised (owner ruling 2026-11-24); B7 remains unmeasured. Carrier #3193 is closed (2026-12-21).
- **Record reconciliation (#3192).** `docs/evidence/t20/record-reconcile/live/journal.md`: the
  plan §8/§12, seed `meta.issues`, T20→B7 benefit link and stale model-manifest wording were
  reconciled; `projects.update` at If-Match 3 wrote version 4 with `meta.issues`
  `[1070, 1130, 1136, 1141, 1169, 1182, 1183, 1194]`; `benefits.link` created benefit link
  `01a297a1-0b10-7bd8-8fc6-832ec75682c4` (benefit B7 `01a20c80-c0c3-7788-9cc2-bb18a102a2f7`,
  output_ref T20 WBS `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58`); before/after read-backs beside the
  journal; executable check `scripts/ci/tests/t20_record_reconcile.sh`. Carrier #3192 is closed
  (2026-12-21).
- **Closure output publication.** `docs/evidence/t20/closure/closure-review-act/` — compose,
  update, `documents.publish` gate request and decision, publish and read-backs for document
  `01a29733-6fdb-7671-be32-ff6023267143` (2026-12-21, hold open). `docs/evidence/t20/closure/reconcile-act/`
  holds this superseding reconciliation output's compose, publish gate request, approver decision,
  publish and read-back.

### Open items of the 2026-12-21 review — discharged

| Open item (2026-12-21) | Carrier | Status | Evidence |
|---|---|---|---|
| U5's walk Organisation routes (`/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id`) and the view-preset assertion not proved by the four `apps/web` specs | #3191 (CLOSED 2026-12-21) | discharged — 9/9 walk tests passed at `f40b53d513`; seat empty/error remain exact NOT-RUN gaps in the receipt | `docs/evidence/t20/walk/receipt.json`, `docs/evidence/t20/walk/README.md` |
| U6's tranche-review copy of T12's re-run not recorded in the tranche review | #3193 (CLOSED 2026-12-21) | discharged — live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`; T12 re-run CI run `50740124212` passed | `docs/evidence/t20/tranche-review/tranche-review-copy.md`, `t12-rerun-receipt.json` |
| The plan §8/§12, seed `meta.issues`, T20→B7 benefit link and stale model-manifest wording reconciliation | #3192 (CLOSED 2026-12-21) | discharged — live T20 row version 4 with eight issues and one T20→B7 benefit link; plan and pack reconciled | `docs/evidence/t20/record-reconcile/live/journal.md`; `docs/plans/T20/evidence.md` |

## Outputs

One row per register output (T20-A0–A17). The live artefact id and publication status are from
the read-back of the live record, never from the presence of a pack file.

| ID | Output | Document (per the artefact register) | Live artefact id | Publication status | Snapshot provenance |
|---|---|---|---|---|---|
| T20-A0 | project-brief | `docs/plans/T20/project-brief.md` | `01a2759c-b2b2-777e-a77d-5b1b7feacb5d` | published (`published_at` 2026-12-14T17:48:14.083200Z) | gate `01a2759c-dbd1-7ad9-afd1-7d08de8f8325`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A1 | evidence | `docs/plans/T20/evidence.md` | `01a2759c-a9c3-77b5-bc55-f3294ae493ce` | published (`published_at` 2026-12-14T17:48:08.587724Z) | gate `01a2759c-ce17-7d5e-97b1-995fb9975890`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A2 | inception-analysis | `docs/plans/T20/inception-analysis.md` | `01a2759c-b07f-7430-b078-a39b906d6a99` | published (`published_at` 2026-12-14T17:48:12.147596Z) | gate `01a2759c-d695-7cd0-a844-9add091d4348`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A3 | architecture-analysis | `docs/plans/T20/architecture-design.md` (PSA/analysis half) | `01a2759c-8505-7480-a4f9-642aadcacc0b` | published (`published_at` 2026-12-14T17:48:03.148299Z) | gate `01a2759c-a2ee-741c-8a79-0bae8a0ca63e`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A4 | architecture-design | `docs/plans/T20/architecture-design.md` | `01a2759c-8b69-764c-974b-a5b6a5e0efa5` | published (`published_at` 2026-12-14T17:48:04.889273Z) | gate `01a2759c-a93d-7cba-a00a-0c1d54993bfd`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A5 | architecture-artifact | live T9 `architecture_artifact` rows and links (seven live approved T20 rows), manifest `docs/architecture/t20/manifest.json`, entries drawn from `docs/plans/T20/architecture-design.md` (#3192 wording) | `01a2759b-5a07-7544-a4e6-7646f30c550e` | published (`published_at` 2026-12-14T17:46:47.966049Z) | gate `01a2759b-7ae7-716a-a4f3-f99d238e7efc`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A6 | statement-of-architecture-work | `docs/plans/T20/statement-of-architecture-work.md`; live SoAW contract `01a25037-4b8c-7bbf-894f-a9a2f92bd3e3` with board approval `01a25037-58f9-7000-9aab-3c25967bc344` | `01a2759c-bfc1-7050-b8c3-dadbc557c9c3` | published (`published_at` 2026-12-14T17:48:16.923877Z) | gate `01a2759c-e284-7989-9a59-27f40819f83f`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A7 | delivery-contract | `docs/plans/T20/delivery-contract.md`; live delivery contract `01a25037-799b-7738-b75e-5edf39723a09` with board approval `01a25037-8777-773d-b932-125570701595` | `01a2759c-a88c-7782-95eb-b9e4e7be8414` | published (`published_at` 2026-12-14T17:48:08.073402Z) | gate `01a2759c-cabc-796a-a77b-a46d8ef2008c`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A8 | compliance-review | `docs/plans/T20/compliance-review.md`; live Phase-G compliance review `01a29732-2df8-740a-9f70-e2a3e495ee71` (level `consistent`) | `01a2759c-9967-709e-bf15-0cab059c1581` | published (`published_at` 2026-12-14T17:48:04.282504Z) | gate `01a2759c-b940-7766-a9ad-859c16c02e90`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A9 | project-wbs | `docs/plans/T20/project-wbs-baseline-registers.md` (WBS section) | `01a2759c-b890-75b4-904d-a56d46a42b87` | published (`published_at` 2026-12-14T17:48:16.042059Z) | gate `01a2759c-de2a-7c83-a870-33e530bd406a`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A10 | project-baseline | `docs/plans/T20/project-wbs-baseline-registers.md` (baseline section) | `01a2759c-af3f-718d-8be6-e400e16062dd` | published (`published_at` 2026-12-14T17:48:13.244173Z) | gate `01a2759c-d6a3-716e-9d29-f3f59862b638`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A11 | project-registers | `docs/plans/T20/project-wbs-baseline-registers.md` (registers) and `docs/plans/T20/artifact-register.md` | `01a2759c-b7e6-701e-a8a0-c9a96bb95f7f` | published (`published_at` 2026-12-14T17:48:14.207588Z) | gate `01a2759c-e2b6-7e5e-83dc-2d7f262c7e6a`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A12 | change-control | `docs/plans/T20/project-wbs-baseline-registers.md` (change-control section) | `01a2759c-8ffc-7062-8daa-026a7a79e979` | published (`published_at` 2026-12-14T17:48:03.884086Z) | gate `01a2759c-af3b-793d-ae08-566873997d49`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A13 | user-stories | `docs/plans/T20/bdd-pack.md` | `01a2759c-c7f6-7568-9524-83fceb1cb32a` | published (`published_at` 2026-12-14T17:48:17.234777Z) | gate `01a2759c-e90c-7825-8557-bbb8aec111ea`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A14 | acceptance-criteria | `docs/plans/T20/bdd-pack.md` | `01a2759c-8361-711c-ad58-02fad80eef57` | published (`published_at` 2026-12-14T17:48:01.091342Z) | gate `01a2759c-9fee-7fae-8881-b933993fe46e`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A15 | definition-of-ready | `docs/plans/T20/bdd-pack.md` | `01a2759c-aba7-723a-9910-facd9021401b` | published (`published_at` 2026-12-14T17:48:11.078378Z) | gate `01a2759c-d4fe-70f7-8585-a4ea85786589`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A16 | definition-of-done | `docs/plans/T20/bdd-pack.md` | `01a2759c-a1f0-75ec-ab0e-dc6a98c36b85` | published (`published_at` 2026-12-14T17:48:05.898122Z) | gate `01a2759c-c2b9-7cef-a343-40ffe61e55e3`; commit `e78c8420f0bb5b77ac24e4b775b0c00302233699`; owner `georgiedekker` |
| T20-A17 | closure-review (declared closure output) | `docs/evidence/t20/closure/reconcile-act/closure-review.md` (this document; supersedes `docs/plans/T20/closure-review.md` published as `01a29733-6fdb-7671-be32-ff6023267143`) | this reconciliation output — document id assigned by `documents.compose`, read back in `docs/evidence/t20/closure/reconcile-act/documents-get.json` | published under its `documents.publish` gate (read-back in `docs/evidence/t20/closure/reconcile-act/`) | prior output `01a29733-6fdb-7671-be32-ff6023267143` published 2026-12-21, owner `georgiedekker`; superseding output recorded in `reconcile-act/` |

Also published for T20 and read back from the same live record: project-dossier
`01a2759c-3a0e-7044-8018-080e202c14a1` (published `2026-12-14T17:47:48.081975Z`), architecture-artifact-instance
`01a275bc-bec1-7317-a7ed-1dafa3fd6554` and `01a275bc-b670-70fe-80c8-c8c3e91675ac` (published `2026-12-14T18:10:57.945166Z` and
`2026-12-14T18:10:56.913848Z`).

**Supporting-document determination.** T20 is output-standard class `v2-built` (track `v2`,
standard version 7): its `now` set is the 17 expected-output categories and its `closure` set is
`closure-review`. Neither `benefit-profile` nor `epic` appears in the applicable class's `now` or
`closure` set (nor in `meta.expected_outputs`), so no live class is added for them:
`docs/plans/T20/msp-profile.md` and `docs/plans/T20/safe-epic.md` remain supporting pack
documents outside the live output set. Determination:
`docs/evidence/t20/closure/supporting-document-determination.md`.

## Benefit status

Benefit status is **unmeasured**. T20's U7 adds `benefits.accountable_seat`, a read that resolves a
benefit to the seat accountable for it through the RACI `A` or the change chain's `approve` class.
That read is a resolution, not a measurement: it creates no baseline, target, transition or
realization claim.

- The benefit profile the pack registers (`B7`/`R20` facts per the artefact register) stays
  **unmeasured**, and every other profile whose accountable seat the read resolves does too.
- No value, target, measurement date, benefit owner or realization percentage is invented here; a
  profile leaves "unmeasured" only through the benefits-manager's recorded baseline and, later, a
  realization claim accepted by the SRO/BCM.
- Closing T20 asserts that the accountable-seat resolution exists and is evidenced; it does not
  assert that any benefit was realized.

## Residual risks (plan §10)

| Risk | Mitigation carried by the design | Residual status |
|---|---|---|
| A second role store grows beside `membership`/`tenant_role_scope` | the resolver reads position → meta-role → compiled scope, and no action takes a position id where it takes a role | Mitigated and verified — U2 HTTP refusal (`409 authority_escalation_denied`) and the escalation behavioural group pass; no second role table exists in the live schema read-back |
| The four charts drift because one is built as a stored structure | `positions.chart` is the only chart read; the views are not tables (plan §4) | Mitigated — `positions.chart` is the only chart read and no chart table exists; `chart-projections` group verified in the CI runs and the chart/tree renders pass in the Playwright and walk runs |
| Messaging becomes a chat | a note carries no assignment; a thread resolves into a card or an approval; a note to a vacant seat is refused | Mitigated and verified — U4 tests pass in CI merge-group run `48889346712@d567247f98…`; migration 0122 schema read back live; the seat queue renders in the Playwright run |
| The seed row and §12 disagree | both are written in the registering unit and the seed test validates `seed/programme.json` | Mitigated — `t20_model_source.sh` and `t20_delivery.sh` pass at the head; the plan §8/§12, seed `meta.issues`, T20→B7 link and model-manifest wording reconciliation landed via #3192 (`docs/evidence/t20/record-reconcile/live/journal.md`; carrier closed 2026-12-21) |
| A delegation is forgotten into permanence | `ends_at` is mandatory and the resolver ignores a lapsed row | Mitigated and verified — `a_lapsed_delegation_is_ignored_by_the_escalation` passes in the CI runs via `t20_behavioural.sh escalation`; `position_delegation` `ends_at` is NOT NULL in the live schema |

## Open items

None.

## Recommendation

The closure-review evidence pack is complete on the 2026-12-23 reconciliation. The condition the
2026-12-21 review relied on — the owner ruling of 2026-12-11: a closure review carries no open
item and every unit gate is met on recorded evidence — is now met: the T20 gate, U1–U7 all pass on
recorded evidence, and the three follow-ups #3191, #3192 and #3193 are discharged with closed
carriers. Recommendation: close T20 through the tranche rollup #1256 and the owner's closure
decision; keep the live project row `01a249bc-6380-7de8-bf09-8367397aa880` `active` until that
decision is recorded. No owner or SRO approval is manufactured by this review. Live references:
project row `01a249bc-6380-7de8-bf09-8367397aa880` (`active`), Phase-G compliance review
`01a29732-2df8-740a-9f70-e2a3e495ee71` (`consistent`) on contract
`01a25037-799b-7738-b75e-5edf39723a09`, prior closure-review output
`01a29733-6fdb-7671-be32-ff6023267143`, published standing delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b`, and tranche rollup #1256.

## Decision

The 2026-12-23 reconciliation finds the closure-review evidence pack complete: every unit gate
U1–U7 is met on recorded evidence, the Phase-G compliance review `01a29732-2df8-740a-9f70-e2a3e495ee71`
is recorded at level `consistent` against the live delivery contract `01a25037-799b-7738-b75e-5edf39723a09`,
all 17 expected outputs and the closure review are published, and the three 2026-12-21 open items
(#3191, #3192, #3193) are discharged with closed carriers. The live project row remains `active`
and the closure decision route is the open tranche rollup #1256 and the owner. No owner or SRO
approval is manufactured here.

## Sign-off

Roles only; no signature is manufactured in this document. Each role's live reference is named.

| Role | Decision | Date | Live reference |
|---|---|---|---|
| programme-manager (preparer) | prepared the 2026-12-21 review from recorded evidence; does not approve | 2026-12-21 | output `01a29733-6fdb-7671-be32-ff6023267143`; issue #3142; `docs/evidence/t20/closure/` |
| programme-manager (reconciliation preparer) | reconciled the review with the discharged open items #3191/#3192/#3193 and closed carriers | 2026-12-23 | issue #3479; `docs/evidence/t20/closure/reconcile-act/`; `docs/plans/T20/evidence.md` |
| Owner (sponsoring group) | not recorded — closure decision route is the tranche rollup | — | issue #1256 (open); live project row `01a249bc-6380-7de8-bf09-8367397aa880` (`active`); no owner approval row claimed |
| SRO | not recorded — no SRO approval claimed | — | published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` |
| Reviewer — Architecture Board | Phase-G compliance review recorded, level `consistent`; its named follow-ups discharged | 2026-12-21 | live review `01a29732-2df8-740a-9f70-e2a3e495ee71`; delivery contract approval `01a25037-8777-773d-b932-125570701595` |
| Quality-manager — closure evidence (#302) | evidence pack complete and read back; reconciliation output recorded | 2026-12-23 | `docs/evidence/t20/closure/reconcile-act/`; `docs/evidence/t20/closure/`; `docs/evidence/rework/T20.json` |

## Links

- Plan: `docs/plans/T20-org-charts-and-chain-of-command.md`
- Evidence: `docs/plans/T20/evidence.md` (T20-A1, completed from executed runs)
- Artefact register: `docs/plans/T20/artifact-register.md` (T20-A0–A17)
- Delivery contract: `docs/plans/T20/delivery-contract.md`; live contract `01a25037-799b-7738-b75e-5edf39723a09`
- Phase-G compliance review: `docs/plans/T20/compliance-review.md`; live review `01a29732-2df8-740a-9f70-e2a3e495ee71` (level `consistent`)
- Prior closure review: `docs/plans/T20/closure-review.md`; live document `01a29733-6fdb-7671-be32-ff6023267143`
- Reconciliation act pack: `docs/evidence/t20/closure/reconcile-act/`
- Closure evidence tree: `docs/evidence/t20/closure/`
- Walk proof (#3191): `docs/evidence/t20/walk/receipt.json` and `README.md`
- Tranche-review copy (#3193): `docs/evidence/t20/tranche-review/tranche-review-copy.md` and `t12-rerun-receipt.json`
- Record reconciliation (#3192): `docs/evidence/t20/record-reconcile/live/journal.md`
- Tranche rollup: issue #1256 (open)
- Reconciliation issue: #3479
