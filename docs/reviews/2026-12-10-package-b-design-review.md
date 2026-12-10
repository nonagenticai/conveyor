# Package B design review — 2026-12-10

Status: accepted · Review date: 2026-12-10 · Unit: conveyor#2124 (P0 slice of work package B) ·
Decision record: `docs/decisions/deferred/0030-package-b-governance-contracts.md` (deferred: the ADR lands with #2139) ·
Absorbs: #2089, #2090, #2091, #2092.

This is the design review P0 requires: each absorbed subject's design is cited at its exact
section; the live state is measured with the command that produced it; every gap is listed and
dispositioned either `refined` (carried into ADR 0030 and the absorbed build) or `accepted`
(kept with its stated reason, or cleared by an owner decision of 2026-12-10). The baseline the
four unit bodies name is `main@f823ff9baa1206eebb9a04cbdad31b553ac1199b`, measured 2026-12-10;
the greps below were run in the unit worktree at that baseline.

Source designs: `docs/SPEC_V2.md` §7 (decision ladder and budgets, incl. §7.5), §8.2–§8.3
(SAFe cadence and MSP programme definition), §11.1–§11.10 (tool estate: definitions, broker,
BYO, data model and actions, storage) and decisions **D62** (`docs/SPEC_V2.md:2187`, MSP
programme definition and benefits realization) and **D63** (`docs/SPEC_V2.md:2188`, TOGAF ADM
as an artefact-typed architecture capability); `docs/plans/slices/S08-governance-modelling.md`;
`docs/plans/slices/S10-copilot-ag-ui.md`.

---

## #2089 — governance: the T9 artefact, board, phase and contract findings

### What the design says

- The architecture capability is an ADM walk over typed rows: `artifact_type`,
  `architecture_artifact`, `architecture_artifact_entry` and `architecture_artifact_link` are
  defined by `migrations/0054_architecture.sql`; every artefact is a typed row whose entries and
  links are rows (D63, `docs/SPEC_V2.md:2188`).
- A phase closes on an approved `architecture_contract`; a delivery project cannot pass design
  without the live contract that governs it; a phase-H review produces exactly one change
  request or kata candidate (D63; `docs/SPEC_V2.md` §8.2 "Lean governance", §11.8).
- The content standard is a mandatory pack filtered by the tailored profile
  (`docs/SPEC_V2.md` §11.8; `S08-governance-modelling.md` lines 8 and 40 declare the
  `architecture.*` action surface and the 11 tables).
- The T9 closure review (`01a1f35f-4630-715e-84d0-93d37760e0ac`) and its retrospective
  (`01a21a10-efcb-7264-9b08-17b16f7d2dee`) are the recorded finding sources; nine items are
  open and the duplicate `architecture_skill_assessment` group
  `01a1f2ca-fdf6-7698-b685-e1e94dd454be` is live.

### Live state

| # | Command | Observed result |
|---|---|---|
| 1 | `grep -rn 'name = "architecture\.' crates/actions/src/architecture.rs` | 40 exported `architecture.*` actions (artefacts, profile, iterations, contracts, phases, reviews, waivers, boards, maturity, skills). No type-create verb: there is no `architecture.artifact_types_create` (or equivalent) in the list. |
| 2 | `grep -rn 'INSERT INTO artifact_type' crates migrations` | Inserts exist only in the store seed path (`crates/store/src/architecture.rs:889`) and migrations `0102`, `0117`, `0118`. No action exposes type creation, so a tenant cannot create a reusable `artifact_type` through the service. |
| 3 | `grep -rn 'architecture_phase.closed\|architecture_artifact.changed\|compliance_review.recorded\|architecture_waiver.granted' crates` | No matches. The four lifecycle literals the plan cites have no emission site. |
| 4 | `grep -rn 'phase_progress\|phases_advance' crates/actions/src/architecture.rs` | `architecture.phases_advance` exists at line 1945; the phase gate and profile tailoring actions exist. Board legality lives in `architecture.board_decide` and `board_sit_decide`. |
| 5 | `ls crates/api/tests/{architecture_artifacts,architecture_capability,togaf_architecture_phases,togaf_h_change,architecture_compliance}.rs` | All five test files exist. |

### Gaps and dispositions

- **GAP-2089-1** — no action creates an `artifact_type`, so the mandatory pack cannot be
  extended by a tenant and P1.1 has no live path. **Disposition:** refined — ADR 0030 (absorbed
  into the package-B build; the action and its refusing test are built from this review).
- **GAP-2089-2** — the pack check can be satisfied on a resolved set while the Phase-E
  requirement set is empty; P1.2/P1.3 need a non-empty guard. **Disposition:** refined —
  ADR 0030.
- **GAP-2089-3** — the acceptance record (`2026-11-25`) is not regenerated from the applied pack
  in a committed artefact. **Disposition:** refined — ADR 0030.
- **GAP-2089-4** — a `governance_body` in draft has no proven transition action and a draft board
  can be linked to an empty charter (v1-p81-4). **Disposition:** refined — ADR 0030.
- **GAP-2089-5** — the plan names `a_systemic_finding_produces_a_kata_candidate`, which does not
  exist; its substance sits inside `a_scope_change_produces_a_change_register_row`. P2.3 offers
  the plan-amendment alternative. **Disposition:** refined — ADR 0030 (amend the plan to the
  existing selector or add the named test; the PR records which).
- **GAP-2089-6** — `phase_progress` does not refuse a draft artefact or a superseded contract
  (v1-w2a-6) by name. **Disposition:** refined — ADR 0030.
- **GAP-2089-7** — an unprojected artefact/link written by tenant A is readable/linkable by
  tenant B (v1-p81-5); profile adoption accepts a random UUID as a board decision (v1-w2a-3);
  a `contracts_request` can retire another project's live contract (v1-w2a-4).
  **Disposition:** refined — ADR 0030 (three refusing tests on the existing actions).
- **GAP-2089-8** — the four lifecycle literals have no named emission site; at least one must be
  asserted by a test. **Disposition:** refined — ADR 0030.
- **GAP-2089-9** — no live phase advance has run (D3 is tests-only), PF-1 still points at its
  superseded document, and the live snapshot's architecture section/read actions are unproven.
  **Disposition:** refined — ADR 0030; the live half rides the #2071 probe path.
- **GAP-2089-10** — the T9 closure review's "pack writes" item is undecided. **Disposition:**
  accepted — ADR 0030 records the write/no-write decision at closure; if write, a linked issue
  carries it (as the unit's P4.4 allows).
- **GAP-2089-11** — duplicate `architecture_skill_assessment` group
  `01a1f2ca-fdf6-7698-b685-e1e94dd454be` is live. **Disposition:** refined — ADR 0030
  (delete-or-supersede action built from this review).

---

## #2090 — governance: the programme, tranche and benefit gates

### What the design says

- `docs/SPEC_V2.md` §8.3 (SAFe 6.0 as programme cadence): a PI is a `programme_cadence(kind='pi')`
  with fixed `starts_on`/`ends_on`; PI planning materialises the next cadence's draft cards from
  the backlog by WSJF under WIP limits and a person approves the plan; a system demo requires
  each completed deliverable to exhibit evidence ("no demo, no credit"); inspect & adapt produces
  lessons and kata candidates; each cadence event is a meeting instance of a tenant
  `meeting_type`.
- D62 (`docs/SPEC_V2.md:2187`) and §8.3 define MSP programme definition and benefits
  realization: `benefit_transition` carries baseline, transition, post-transition measurement
  and retirement; a benefit without baseline, target, method and owner is refused; a programme
  closes only with a realization plan that names post-closure measurement.
- §7.2 (laya contract) treats a refinement change as a gated policy change; §7.5 names the
  budget refusal code `budget_exceeded`.
- The five closure reviews named in the unit (T10, T10 retrospective, T2, S20, T16), plus
  S06b's `S06b-R2` risk rows, are the finding source.

### Live state

| # | Command | Observed result |
|---|---|---|
| 1 | `sed -n '176,215p' migrations/0044_plan_spine.sql` | `programme_cadence` exists with `id`, `tenant_id`, `programme_id`, `kind` in (`pi`,`sprint`,`demo`,`retro`,`refinement`), `period`, `state`, `meta`, `version`, timestamps; RLS on. No `starts_on`/`ends_on`. |
| 2 | `grep -rn 'cadences\.' crates/actions/tests/registry.rs` | Registered: `cadences.create`, `.update`, `.delete`, `.list`, `.approve_plan`, `.materialise`, `.credit_demo`, `.credit_list`. No `cadences.plan`, `.demo`, `.retro`, `.refine`. |
| 3 | `grep -n '"benefits\.' crates/actions/tests/registry.rs` | 16 benefit verbs (`create`, `update`, `measure`, `transition_upsert`, …). None of `benefits.strategy`, `benefits.realization_plan`, `benefits.report`. |
| 4 | `grep -rn 'planned_cadence_id' crates migrations` | No matches: `wbs_node` carries no planned-cadence column. |
| 5 | `grep -n 'fn benefits_update' crates/actions/src/spine/mod.rs` | `benefits_update` exists at line 3922; `BenefitBaselineMissing` is defined at `crates/domain/src/spine.rs:199-200` and mapped to `benefit_baseline_missing` at `crates/actions/src/spine/mod.rs:244-246`. |
| 6 | `grep -rn 'programme_demo_credit' crates migrations` | Table is written by `cadences.credit_demo` (`crates/actions/src/spine/mod.rs:5199`, store `credit_demo_tx` at `crates/store/src/spine.rs:4863`). This is the mechanism the 2026-12-10 owner decision replaces (see below). |

### Cadence design (#2090, P3) — recorded here, built from this review

- **Fields that exist today:** `programme_cadence(id, tenant_id, programme_id, kind, period,
  state, meta, version, created_at, updated_at)`; kinds `pi`, `sprint`, `demo`, `retro`,
  `refinement`. Tranche binding and forum-type binding are carried in `meta`/the cadence output
  (`crates/actions/src/spine/mod.rs:4366-4460`).
- **Actions that exist today:** `cadences.create|update|delete|list|approve_plan|materialise|
  credit_demo|credit_list`.
- **Execution actions the design names and that are to be built from this review:**
  `cadences.plan`, `cadences.demo`, `cadences.retro`, `cadences.refine` (the cadence cycle:
  plan the PI, exhibit evidence at the demo, produce lessons at the retro, re-score WSJF at
  refinement) and `benefits.strategy`, `benefits.realization_plan`, `benefits.report` (the MSP
  benefit track). Each is an `ActionSpec` over the existing rows; none widens the cadence table
  beyond reading `programme_cadence` and the programme/WBS rows. `wbs_node.planned_cadence_id`
  is added so a later PI does not re-select an item.
- **Demo record:** the owner decision of 2026-12-10 is that the **designed approval row** is the
  demo record, not the `programme_demo_credit` table. The absorbed build moves `cadences.demo`
  and the credit read onto the approval row and retires the table's use as the record; the
  existing `cadences.credit_*` verbs are reconciled at that build.

### Gaps and dispositions

- **GAP-2090-1** — `benefits.update(status='realized')` is unguarded while the transition path
  refuses a missing baseline. **Disposition:** refined — ADR 0030.
- **GAP-2090-2** — benefit measurement has no typed baseline/post values (v1-p83-2); BCM and
  benefit ownership are free text (v1-p83-3). **Disposition:** refined — ADR 0030.
- **GAP-2090-3** — tranche baselines are nullable and unapproved (v1-p83-4); PMP closure reads
  only the scope baseline (v1-p83-6). **Disposition:** refined — ADR 0030.
- **GAP-2090-4** — `programmes.update` closes without a closure review and a plan (v1-p83-5).
  **Disposition:** refined — ADR 0030.
- **GAP-2090-5** — tranche authorisation and review evidence are presence-only (v1-p83-1).
  **Disposition:** refined — ADR 0030.
- **GAP-2090-6** — factory `meta.closure_outputs` omits `project-brief` and `evidence`.
  **Disposition:** refined — ADR 0030.
- **GAP-2090-7** — `refinements.publish` is ungated though §7.2 treats a refinement change as a
  gated policy change (v1-t2-3). **Disposition:** refined — ADR 0030.
- **GAP-2090-8** — a human decision may cite any approved approval rather than the gate that
  posed its question (v1-t2-6). **Disposition:** refined — ADR 0030.
- **GAP-2090-9** — budget refusal ships as `tool_budget_exceeded` where §7.5 names
  `budget_exceeded` (v1-t2-5). **Disposition:** refined — ADR 0030.
- **GAP-2090-10** — the cadence execution actions are undecided and unbuilt (see the cadence
  design above). **Disposition:** refined — ADR 0030 (built from this review).
- **GAP-2090-11** — `wbs_node.planned_cadence_id` does not exist, so a later PI can re-select a
  planned item. **Disposition:** refined — ADR 0030.
- **GAP-2090-12** — lessons need no evidence and emit no kata candidates (v1-p82-6); the lesson
  table is unreconciled with T8/T5; the PI backlog may read another project's WBS (v1-p82-5).
  **Disposition:** refined — ADR 0030.
- **GAP-2090-13** — `crates/actions/tests/safe_cadence.rs` exists but
  `crates/actions/tests/cadence_t10.rs` does not. **Disposition:** refined — ADR 0030 (the T10
  cadence test target is added with the execution actions).
- **GAP-2090-14** — `project_in_unauthorised_tranche:S20` stays a P0 until tranche 9 is
  authorised. **Disposition:** accepted — ADR 0030 records the sponsoring group's authorisation
  of tranche 9 on 2026-12-10; the P0 clears on that record, not on a code change.
- **GAP-2090-15** — T16 has no live delivery contract; the 2026-11-23 claim supersedes it.
  **Disposition:** accepted — ADR 0030 records the T16 delivery-contract request raised and
  signed on 2026-12-10 and the old claim kept as unedited history.
- **GAP-2090-16** — S06b-R2 licence-availability risk and the token-hash cache blast radius are
  registered but carry no mitigation or review date. **Disposition:** accepted — ADR 0030
  records the licence-availability and token-hash cache mitigation and names its review date.

---

## #2091 — agent layer: the coach contract, claim races and copilot quorum

### What the design says

- `S10-copilot-ag-ui.md` (lines 22, 32, 36): a copilot proposal is an S06 approval; the agent
  surface is a projection of `ActionSpec`s filtered by scopes; a destructive tool call becomes an
  approval; AG-UI is "only on S0 evidence" — its live consumer is the question S10-R4 records.
- The coach contract: `coach_remedy` is the remedy action; `T4-AM-01` is the 5×6
  class-by-action refusal matrix; `migrations/0057_coach.sql` carries the
  `uq_coach_interruption_open` concurrency constraint; the six Gets handoff opens a kata at
  `kata.open`; flow/WIP counts delivery cards, not coach cards (D-T4-3).
- The seven closure reviews (T4, T4 retrospective, S03, S10, S06d, T7, T8) supply the items
  `v1-p6-2/4/5/6`, `D-T4-3`, `v1-s03-1/2`, `v1-u5-copilot-gate-quorum`, `S10-R4`, `S06d-R1`,
  `S06d-R2`, `S10-I3`, `S06d-I3`, `T4-AM-01`.

### Live state

| # | Command | Observed result |
|---|---|---|
| 1 | `grep -n 'fn coach_remedy\|coach_remedy' crates/actions/src/coach.rs` | `async fn coach_remedy` at line 1398. |
| 2 | `grep -n 'uq_coach_interruption_open' migrations/0057_coach.sql` | `CREATE UNIQUE INDEX uq_coach_interruption_open` at line 70. |
| 3 | `ls crates/store/tests/{coach_remedy,claim_race}.rs` | Both present; `claim_race.rs` proves the 32-racer one-card race. |
| 4 | `ls crates/actions/tests/{coach,coach_queue,board,board_satellites}.rs` | All four present. |
| 5 | `ls crates/actions/tests/{approvals,refinement_gate}.rs` | Both **absent** — the LIFE.9 and LIFE.8 test targets do not exist yet (they belong to #2090's build, and are recorded here because #2091's P5.1 depends on the seed/action contract test file). |
| 6 | `ls crates/actions/tests/cadence_t10.rs` | Absent. |

### Gaps and dispositions

- **GAP-2091-1** — the T4-AM-01 5×6 matrix is not enforced cell-by-cell in `coach_remedy`; only
  the class-derived default and confidence floor gate. **Disposition:** refined — ADR 0030.
- **GAP-2091-2** — no test proves the concurrent-signature race under
  `uq_coach_interruption_open`. **Disposition:** refined — ADR 0030.
- **GAP-2091-3** — a systemic finding stops at the process-run id and does not open a kata
  candidate (v1-p6-2). **Disposition:** refined — ADR 0030.
- **GAP-2091-4** — the per-card cap and live-run skip drop distinct signatures (v1-p6-4); only
  `failed` produces an interruption, not timed-out/interrupted (v1-p6-5). **Disposition:**
  refined — ADR 0030.
- **GAP-2091-5** — `cards.create` can mint an orphan coach card (v1-p6-6); flow/WIP counts coach
  cards (D-T4-3). **Disposition:** refined — ADR 0030.
- **GAP-2091-6** — the seven walk-board write verbs are unproven live (#912 closed on the
  screen, not on the action round-trip). **Disposition:** refined — ADR 0030.
- **GAP-2091-7** — no test races 32 distinct `app_users` against one live lease; the
  same-assignee arm of `claim_card_tx` is unreconciled with renewal semantics (v1-s03-1).
  **Disposition:** refined — ADR 0030 (P3.1's two allowed shapes).
- **GAP-2091-8** — the archive claim does not name the two board-scan indexes and the lease/search
  indexes (v1-s03-2); the run-tree reference cites migration 0033 rather than 0037 with
  `workflow_step_id` and has one reader. **Disposition:** refined — ADR 0030.
- **GAP-2091-9** — the copilot proposal gate bypasses the tenant quorum
  (v1-u5-copilot-gate-quorum). **Disposition:** refined — ADR 0030.
- **GAP-2091-10** — the AG-UI adapter's live consumer is unresolved (S10-R4). **Disposition:**
  refined — ADR 0030 (the build names the consumer or records retirement in the module header).
- **GAP-2091-11** — the close sweep can lose a closure notice between the status guard and the
  sweep (S06d-R1); a retryable status can replay a business refusal (S06d-R2). **Disposition:**
  refined — ADR 0030.
- **GAP-2091-12** — incident-reference lessons return a 500 rather than a typed 422 before T7's
  table exists. **Disposition:** refined — ADR 0030.
- **GAP-2091-13** — the seed grant `coach.remedy` is absent from the v2 process's
  `allowed_actions`; the four recorded design deviations (migration, column, card type,
  placement) are unresolved. **Disposition:** refined — ADR 0030.
- **GAP-2091-14** — the full workspace suite has not been re-run after the five-failure fix
  (S06d-I3). **Disposition:** refined — ADR 0030 (the suite is the build's exit gate).

---

## #2092 — toolkit: the catalogue, authoring, binding and spend surfaces

### What the design says

- `docs/SPEC_V2.md` §11.1 defines five things with one owner each (tool, toolkit, tool binding,
  tool grant, tool call); §11.3 makes `tools.call` the **only** way a conveyor-internal run
  reaches a job backend, and says the twelve V1 external actions are the seed of the registry
  and migrate in T13 — `artifacts.list` onto the storage adapter (§11.10), `billing.summary` onto
  the ledger (#46), `workers.list`/`providers.list` onto the durable queue and host registry.
- §11.2 says `worker-management` is legacy and the conveyor's own durable queue replaces it, so
  it is **not bound**; `billing_service` and `licenses` are usage/entitlement facts, not job
  toolkits.
- §11.5 (BYO tools, D42) and §11.6 (tools that generate tools, D43) define the authoring surface;
  §11.8 fixes the four tables (`tool`, `toolkit`, `tool_binding`, `tool_call`) and makes every
  action an `ActionSpec`; §11.9 defines `tools.probe` and retirement.
- The T13/T14/T15 closure reviews and `docs/evidence/closure-open-items.json` are the finding
  source; the four draft toolkits are `worker_management`, `billing`, `artifacts`, `retrieval`.

### Live state

| # | Command | Observed result |
|---|---|---|
| 1 | `grep -rn 'name = "tools\.' crates/actions/src` | Eight `tools.*` action names: `tools.list`, `tools.get`, `tools.probe`, `tools.usage`, `tools.retire`, `tools.contract_check` (six distinct verbs across `toolkits/*.rs`). No catalogue-authoring, promotion, binding or spend verbs; `crates/actions/tests/toolkit_catalogue.rs` is **absent**. |
| 2 | `grep -rn 'INSERT INTO tool_binding' crates` | Matches only in test files (`tool_catalogue.rs`, `estate_toolkits.rs`, `tool_authoring.rs`, `byo_tools.rs`, `agent_run_resolved.rs`, `tool_ledger.rs`, `tool_budget.rs`, …). No production writer exists (v1-p111-1). |
| 3 | `grep -rn 'in.memory\|InMemory\|fallback' crates/actions/src/tools.rs crates/actions/src/toolkits/*.rs` | No matches: the memory-fallback claim (v1-p1110-1) is not located in these files at this baseline; it remains a gap until the store open path is found and made to refuse. |
| 4 | `grep -rn '"artifacts\.\|"billing\.\|"workers\.\|"retrieval\.\|"knowledge\.' crates/actions/src crates/actions/tests/registry.rs` | `artifacts.list` (`crates/actions/src/documents/artifacts.rs:42`), `billing.summary` (`crates/actions/src/metrics/mod.rs:1144`), `workers.list` (`crates/actions/src/workers.rs:75`), `retrieval.query` (`crates/actions/src/integrations/external.rs:252`), `knowledge.query` (`crates/actions/src/knowledge/query.rs:58`). |
| 5 | `list crates/actions/tests/toolkit_catalogue.rs` | Absent; the eleven-of-twelve unbuilt catalogue actions have no inventory test. |

### Native-feature review of the four draft toolkits

Each draft is tested against a real conveyor feature found by grep at this baseline. None rests
on an invented symbol. All four are decisions of 2026-12-10, recorded in ADR 0030.

| Draft toolkit | Native conveyor feature that covers it | Evidence (path:symbol) | Disposition |
|---|---|---|---|
| worker_management | The conveyor's own durable job queue and host registry replace the legacy worker service; §11.2 states it is legacy and not bound (no toolkit row is needed). | `crates/store/src/jobs.rs:126 claim` (also `claim_batch`, `renew`, `enqueue`) and `crates/actions/src/workers.rs:75 workers_list` ("read from the conveyor's own queue and host registry", §11.3). | **Disposition:** accepted — keep draft/unpublished by design; native durable queue + `workers.list`/`workers.leases` cover it; no promotion. |
| billing | The conveyor's metering ledger covers spend and usage; `billing_service` remains the charging system (D52), and `billing.summary` reads the ledger (#46). | `crates/actions/src/metrics/mod.rs:1144 billing_summary` (action `billing.summary`, line 1154 fn) over `inference_call`/`tool_call`; §11.3 and §8.3 D52. | **Disposition:** accepted — keep draft/unpublished by design; `billing.summary` + billing reconciliation cover it; no job-toolkit promotion. |
| artifacts | The document catalogue and the direct-MinIO storage adapter cover artefacts; `artifacts.list` was migrated onto them by #450. | `crates/actions/src/documents/artifacts.rs:52 artifacts_list` (action `artifacts.list`, line 42); §11.10 direct-MinIO tenant-separated storage adapter (D57). | **Disposition:** accepted — keep draft/unpublished by design; `artifacts.list` + the §11.10 adapter are the native path; no promotion. |
| retrieval | Pinned-leaf retrieval over `strata_rag` is already a conveyor capability through `retrieval.query` and `knowledge.query`; a job that searches uses the retrieval toolkit like any other tool (§11.3). | `crates/actions/src/integrations/external.rs:252` action `retrieval.query` (schema requires `query`, lines 299–314); `crates/actions/src/knowledge/query.rs:58 knowledge_query`. | **Disposition:** accepted — keep draft/unpublished by design; `retrieval.query`/`knowledge.query` cover it; no promotion. |

### Gaps and dispositions

- **GAP-2092-1** — eleven of the design's twelve catalogue actions are unbuilt and there is no
  inventory test (`crates/actions/tests/toolkit_catalogue.rs` absent). **Disposition:** refined —
  ADR 0030 (built from this review; every verb resolves to an exported action or a recorded
  T14/T15 home).
- **GAP-2092-2** — `tool_binding` has no production writer; every insert at this baseline is a
  test fixture (v1-p111-1). **Disposition:** refined — ADR 0030.
- **GAP-2092-3** — the store's no-endpoint behaviour is not proven to refuse rather than fall
  back to memory (v1-p1110-1); the fallback is not located in
  `crates/actions/src/tools.rs`/`toolkits/*.rs` at this baseline. **Disposition:** refined —
  ADR 0030 (locate the store open path and make it a configuration error).
- **GAP-2092-4** — the destructive execution path is proved only for its refusal; no execution +
  audit row test. **Disposition:** refined — ADR 0030.
- **GAP-2092-5** — no dedicated OpenAPI 3.1 fixture, so the typed-refusal half is unproven
  (T15-R1). **Disposition:** refined — ADR 0030.
- **GAP-2092-6** — the five open v1 items (`v1-w4a-5`, `v1-p111-3`, `v1-p118-2`, `v1-w4a-6`,
  `v1-u5a-tool-idempotency-publish-1`) have no carrier ledger check. **Disposition:** refined —
  ADR 0030.
- **GAP-2092-7** — `scientific_processor` is unpublished and unpromoted; the six-toolkit
  catalogue of 2026-11-26 diverges from the live four-toolkit re-measure with no disposition for
  the two missing toolkits. **Disposition:** refined — ADR 0030 (probe + census scripts).
- **GAP-2092-8** — the job-path decision (broker only vs external actions as engine actions) is
  unrecorded. **Disposition:** accepted — ADR 0030 records the owner decision of 2026-12-10: the
  broker (`tools.call`) is the only job path.
- **GAP-2092-9** — BYO publication (v1-w4a-6) is unbuilt/unwaived. **Disposition:** accepted —
  ADR 0030 records the owner decision: BYO publishes end to end for commercial tenants, while
  development and owner tenants (fr-test plus one execution tenant) use the local GPU services.
- **GAP-2092-10** — the four draft toolkits sit unclassified between promoted and draft.
  **Disposition:** accepted — each has native coverage (table above) and is kept a draft outside
  the published gate, with the reason recorded here and in ADR 0030.

---

## Review outcome

Every gap above is dispositioned; none is left open without a carrier. The refinements are
carried by ADR 0030 and are built in the remainder of work package B. The accepted items are
owner decisions of 2026-12-10 or recorded risks with a named review date; they are not silent
deferrals.
