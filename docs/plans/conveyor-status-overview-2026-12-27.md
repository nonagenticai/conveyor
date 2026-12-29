---
document: conveyor-status-overview-2026-12-27
title: Conveyor — grounded status overview (2026-12-27)
version: 1
status: current
category: programme-assessment
programme: conveyor buildout
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# Conveyor — grounded status overview (2026-12-27)

- **Baseline:** `origin/main @ e33e2d909c569aaa3ba55a5752b775f37b7306cf` (2026-12-27).
- **Status snapshot:** PR/check/run states are **as of 2026-12-27T16:37Z** — re-run §5 before acting.
- **After the audit snapshot (16:37Z):** measured 16:51Z — main moved to `83b545c8` when PR #4223
  merged at 16:45:54Z; PR #4255's previous-head shards finished 25 pass / 3 fail (`verify-key`,
  `checks-fast`, `checks`), then a new commit `fa4babe5` (16:49:35Z, quoting the r04 README
  rationale YAML for pandoc) started a fresh run (in progress at 16:51Z, BLOCKED); the open-PR set
  is 15 stable + 1 transient registry PR (#4271) = 16. Measurements below are at baseline `e33e2d909c`.
- **Method:** four parallel read-only audits of the tree at the baseline — (A) execution engine and
  agent runtime, (B) programme record and governance actions, (C) evidence/acceptance pipeline and
  the G1–G9 gate rules, (D) repo/CI health and the plan of record. Every claim below is read from
  code/data at the baseline or from a read-only command. No Rust was compiled or tested locally (CI
  is the compile verdict); no database or cluster was queried — live DB row counts are
  **UNVERIFIED** and marked. Labels: **VERIFIED** (read/run at the baseline), **INFERRED**,
  **UNVERIFIED**.
- **Companion plan:** `~/.claude/plans/conveyor-first-close-plan-2026-12-27.md` (the 2026-12-27
  close plan). §4 lists where this measurement corrects it.

## 0. The short answer

> **Terms.** *receipt* — JSON the verifier reads; *snapshot* — committed design-pack data at a git
> sha; *ratchet* — may stay at the accepted count, must not grow; *release grant* — the operations
> a run's release snapshot allows; *PI plan* — programme-increment plan; *WBS* / *card_id* —
> work-package node / the board card that executes it.

Conveyor today is **a governance record, a delivery-contract machine, and a bounded LLM agent
step**. It is **not** an autonomous delivery engine.

- It can run **one bounded `agent.run` loop** (model via the inference-router, tools via the action
  registry and the broker) and **one work-package delivery step**. The `internal_agent` executor
  itself only composes a **draft document**; but a bound run pinned to the seeded `backend_engineer`
  release can dispatch `coding.jobs.create`/`coding.test_runs.create` to the external `coding`
  service, and a started `development_*` process agent can call the 29 coding tools via
  `tools.call` (a process step runs with `release: None` and no release-grant narrowing). No seed
  release grants any `github.*` op — still no PR or merge.
- It **cannot** run a programme, project, work package or task end-to-end on its own: no executor
  edits code in-repo, runs a test, opens a PR or merges. The claim → branch → implement → PR →
  merge chain is performed by external Claude Code sessions (the issue/PR protocol), and conveyor
  records and gates it.
- The programme record is **not strictly frozen**: no action moves tranche 0 `planned → authorised`,
  and while all tranches are `planned` no programme project can start or close. But
  `review_tranche_tx` accepts a `planned` tranche (`spine.rs:1962-1967`), so a governed `continue`
  review of tranche 0 closes it and authorises tranche 1; a `closed` tranche passes the start gate
  (`spine.rs:6648`), standalone projects are unaffected (`spine.rs:6639`), and the sequencing gate
  is inactive only while no tranche is `authorised|in_review`.
- The evidence pipeline that would prove "done" has **no producers**: 3 scenario-run receipts
  (offline anchor checks), 0 live-probe, 0 CI-pin; 64 of 75 project receipts are stale; only 1 of
  75 projects is PROVEN and it is stale against the snapshot CI installed; 52 P0/P1 conformance
  gaps are accepted under a ratchet; **no G1–G9 evaluator exists**.
- **main is red in practice**: `design-pack-publish` (push main) fails three data checks; the
  `ci-public` push run is green only because `merge_proven` skips the heavy jobs on push. The fix
  for #4235 is open as PR #4255 (itself now blocked on a pandoc failure in its new README.md).

## 1. Question 1 — what is conveyor actually capable of right now?

### 1.1 By level

| Level | Can conveyor execute it on its own today? | Evidence (baseline) | Limitation / what is missing |
|---|---|---|---|
| **Programme / tranche** | **No.** Record + gate only; one unattended tick drafts cards from an *already human-approved* PI plan. | `crates/actions/src/programme.rs:352` `assert_project_can_start`; `apps/server/src/cadence.rs:1-14,24` (unapproved plan drafts nothing); tranche state changes are human-invoked actions (`tranches.update` cannot change state). | Nothing sequences projects in a tranche, authorises a tranche, or reviews/advances it unattended. |
| **Project** | **No end-to-end — one bounded start-analysis process only.** | `crates/actions/src/board/projects.rs:799,901` `projects.execute` starts `project_start_request_analysis.READY`; the same start seam also runs unattended from `wip.pull` (`board/pull.rs:182`), activation (`projects.rs:1870`), cadence (`cadence.rs:54`) and create-handoff (`projects.rs:1009,1089`); its agent's tools are documents/cards only (`seed/processes/types/project_start_request_analysis.yaml:10-17`). | Nothing turns the project into delivered work; no implementation, PR or deploy unless a caller invokes `development_projects.*`. |
| **Work package** | **No end-to-end.** One bounded step exists: a bound, INVEST-ready card → queued delivery run → `run.execute` → `internal_agent` executor → one `agent.run` loop → `documents.compose` draft (+ optional `gate.precheck`, optional `ladder.apply_draft`). No in-repo code edit, test, PR or merge. | `board/pull.rs:53`, `board/delivery.rs:54,218-240`, `control/run_create.rs:84,141,335-339`; executor `executor/internal_agent.rs:108,317,346,418,480,527-548`; only two registered executor kinds — `procedure` (always refuses, `executor/procedure.rs:42-50`) and `internal_agent` (`executor/mod.rs:109-120`, `domain/src/executor.rs:20-23`). | A delivery `RunExecutor`; card→process start wiring (`cards.move` starts no run, `board/cards.rs:922`); a PR/merge caller; a bridge to `development_projects.record_step`/`close`. `dev.open` requires an already-pushed `issue/<n>-*` lane (`development.rs:4188-4198`); the review gate is human (`development.rs:1992`). Agents carry `tools.call` (coding toolkit granted, see §1.2) but no release narrows/grants it on a bound delivery run. See §2 C1–C5. |
| **Task** | **No — not an executable unit at all.** | `tasks.*` are board checklist rows (`board/tasks.rs`); `run` has no task FK (every `ALTER TABLE run` migration checked). | A task→card/run model, or a rule that a task is always materialised as a card. |
| **Agent / run step** | **Yes, within caps and the granted tool surface.** | Pure loop `crates/workflow/src/agent.rs` (caps 8/32 turns, 20/50 tool calls, 300/1200 s); driver `crates/actions/src/workflow/agent.rs:1765`; model via `inference.chat` → inference-router (`integrations/inference.rs:151`); tools via `invoke` / `tools.call` broker (`broker.rs:1207`). | The loop stops at a `run_step` row. A bound run is narrowed by its release grant; a process step runs with `release: None` (`workflow/agent.rs:2135-2155`) and the broker skips the release-grant check without a job binding (`broker.rs:465-485`), so its tools are the durable toolkit grant under `tools.call`. |

### 1.2 The autonomous chain that exists — and where it stops

```
worker tick (schedule materialise + cadence on an approved PI plan)
  → wip.pull (card moved into active / assigned)
  → create_bound_run_tx (DoR gate, plan pin, enqueue run.execute)
  → run.execute → internal_agent executor
  → one agent.run loop (inference.chat + granted tools)
  → documents.compose (draft) → gate.precheck → finish_succeeded / waiting_approval
  ■ STOP — no github.* op, PR or merge follows (a bound backend_engineer run may dispatch
    coding.jobs.create / coding.test_runs.create; a started development_* process agent may
    call the 29 coding tools via tools.call — external coding service, UNVERIFIED deployed)
```

- One worker process (`apps/server/src/worker.rs:270-374`) polls jobs; job kinds dispatch to
  `workflow.node`, `process.step`, `run.execute`, `run.resume`, `run.reap`, `err.card`, and the
  benchmark/eval/publish jobs (`worker.rs:756-832`). K8s Jobs are used only for media / verify /
  benchmark (`runner_dispatch.rs:63-97`, `crates/runner`).
- A `Project` run with no binding is a no-op (`executor/mod.rs:579-641`); a delivery card without a
  binding cannot even move into Active (`board/cards.rs:1012`).
- Seeded `development_*` processes are **never started** by a card move; the `process_runs_start`
  callers are projects, coach, ingest, blog, incidents, call, m6, plus a workflow `procedure` node
  (`workflow/node.rs:819`), the benchmark producer (`benchmark_producer.rs:1233`) and the action
  surface/web UI — none triggered by a card move.
- 1,421 `#[crate::action(` declarations + 116 `ActionRegistration::new` in `crates/actions/src`;
  the action registry, HTTP/OpenAPI and MCP projection all exist and are real. The delivery gap is
  the executor and its wiring, not the action surface.
- The seeded `coding` (29 tools) and `github` (37 tools) toolkits call the external `coding`
  service (`CONVEYOR_EXTERNAL_CODING_URL`, `github_gateway.rs:44`), which is **not in this
  repository**. The seed **does** grant them: `seed/agent-grants.json` gives the coding toolkit
  (write; 29 tools, 27 for the report-only 39th) to 39 agents including all 8 `development_*`;
  `seed/tenant-tool-bindings.json` binds coding/github to `backend_engineer`, `qa_engineer` and
  `reviewer`; `docs/evidence/agent-wiring/role-text.json` records 39 coding grants in seed, **38
  applied live** (2026-12-23; `code_duplication_analysis` is report-only, `enabled: false`).
  Process agents carry `tools.call` and run with `release: None` (`workflow/agent.rs:2135-2155`);
  the broker skips the release-grant check without a job binding (`broker.rs:465-485`), so the 29
  coding tools are projected without release narrowing. A bound `internal_agent` run on the seeded
  `backend_engineer` release (`seed/organisation.json:226-260`) is offered only
  `coding.jobs.create|get` and `coding.test_runs.create`. No seed release grants any `github.*`
  op, so still no PR/merge. Whether the external `coding` service exists is **UNVERIFIED**.

### 1.3 The programme record: all-planned, no genesis authorisation

| Source | Projects | Tranches | WBS | Notes |
|---|---:|---:|---:|---|
| A3 plan `docs/plans/architecture/a3-remediation-plan.json` | **85** | **14** (0–13, **all `planned`**) | 565 = 170 phase + **310 work_package** + 85 deliverable; 3,155 `needs` edges | sha256 `147ed845…`; **0 of 310 WPs carry a `card_id`** |
| Seed `seed/programme.json` + `seed/programme-definition.json` | 75 | 17 (closed 1, authorised 1, planned 15) | — | loader forces **every** tranche to `planned` (`crates/store/src/seed_programme.rs:632`) |
| Committed snapshot `3d38a377…` (`docs/plans/PROGRAMME-PROGRESS.md`) | 83 | 18 (2 authorised — 15 and 17 — 16 closed) | 177 | pre-reset record; the sequencing gate sees >1 authorised → not in force |

- **No governed `planned → authorised` path exists for tranche 0.** `tranches.reopen` refuses a
  `planned` tranche (`crates/store/src/spine.rs:2620-2623`, `TrancheNotReopenable`); `tranches.authorise`
  needs a `continue` review of tranche n−1 (`spine.rs:2101,2123`); a `continue` review only ever
  targets n+1 (`spine.rs:1975-2012`). The only writers of `authorised` are those two and
  `reopen_tranche_tx`, itself unreachable from `planned`. Gap `surface-authorise-planned-genesis`
  is open with no PR.
- Consequence: while all tranches are `planned`, `assert_project_tranche_authorised_tx`
  (`spine.rs:6633-6722`) refuses start and close with `tranche_not_authorised`; standalone projects
  are unaffected (`spine.rs:6639`). But a `planned` tranche is reviewable — `review_tranche_tx`
  accepts it (`spine.rs:1962-1967`) — so a governed `continue` review of tranche 0 closes it and
  authorises tranche 1 (`spine.rs:1975-2070`), and a `closed` tranche passes the start/close gate
  (`spine.rs:6648`). The sequencing rules return `[]` / skip when no tranche is
  `authorised|in_review` (`scripts/ci/issue_contract.py:1650-1674,2077-2079`;
  `scripts/audit-programme-conformance.py:992,1040,1194`) — **a green run today proves nothing**.
- The A4 acceptance is **unsigned** on main (`a4-acceptance-dossier.md:4,167`;
  `a4-verification-2026-12-26.json` `acceptance.status: "unsigned"`). The A4 recording plan is
  stale: built on plan sha `3186791d…` (80 projects / 294 WPs) vs the current plan `147ed845…`
  (85 / 310). PR #4228 carries a 2026-12-27 owner-direction record and a claimed live apply —
  not on main, UNVERIFIED live.
- `projects.close` enforces closure outputs, closure-review open items, authorised tranche,
  approved closure gate with a distinct approver and a human decision, charter/scope/contract/
  Phase-G/registers/accepted deliverable (`crates/actions/src/programme.rs:491-821`) — but **no
  general open-card or open-run check** (only open P0 findings/rework cards, `programme.rs:1196-1227`).
- `projects.baseline` requires a `card_id` on every work package (`crates/actions/src/pm/mod.rs:916-920`)
  and an approved charter gate (`pm/mod.rs:883-888`, `409 charter_not_approved`); with 310/310 WPs
  card-less, no project scope baseline can be recorded.
- Actions that do exist: `benefits.measure` (`spine/mod.rs:4362`), `benefits.transition_upsert`
  (`:4848`), `projects.baseline` (`pm/mod.rs:814`), `wbs.update` accepted-with-evidence
  (`spine/mod.rs:1913,1991-2000`), `tranches.reopen/authorise/review/resume`. Missing on main:
  WBS needs-edge actions/table, definition-jobs action, typed acceptance — all in open PR #3841.

### 1.4 The evidence pipeline (measured at the baseline)

| Fact | Measured | Source |
|---|---|---|
| Acceptance manifests | **75** files; **3** (T2, T13, T16) declare `[[scope]]` + `[[scenario]]` (21 scenario rows, **0 live**) and `evidence_class="behavioural"`; **72 have none** | `acceptance/programme/*.toml` |
| Scenario-run receipts | **3** (`docs/evidence/rework/{T2,T13,T16}/scenario-runs.json`), all pass `evaluate_scenario_runs` at HEAD — but their commands are **offline anchor/grep checks**, not executed Rust tests | T16 receipt's own `limitations`; `scripts/ci/tests/t1_t2_declared_rules.sh:23-25` |
| Live-probe receipts | **0** | `find docs/evidence -name live-probe.json` |
| CI-pin receipts | **0**; 8 manifests call `--ci-evidence-pin` and get exit 3 | `verify-project.py:2293,2436,2465` |
| Producers for `scenario-runs/v1`, `live-probe/v1`, `ci-evidence.json` | **none exists** — only the verifier reads them | grep whole repo |
| Claims ledger `docs/evidence/claims.json` | 3,944 rows: PROVEN **992** (action 954, screen 34, instrument 3, project **1 = T10**), UNPROVEN **2,949**, HONEST-EMPTY 2, MISSING 1; **outputs 2,227 → 0 PROVEN** | JSON read |
| Project-acceptance receipts | **75** (53 green / 22 red); **11 at the committed snapshot `3d38a377…`** (10 green, T12 red), **64 stale**; **0 at the CI-installed `4b68fda4a1`** | `docs/evidence/rework/*.json` |
| T10 PROVEN | not stale by sha against the committed snapshot `3d38a377…`; **stale against the snapshot CI installed (`4b68fda4a1`, 2,260 outputs)** — `design-pack-publish` fails on it; and it would now fail `scope-coverage-missing` (no `scope_coverage` check, no exception) | `design-pack-publish` log; `verify-project.py:3085-3131` |
| Conformance baseline | **52 accepted P0/P1 gaps** (17 P0: 15 `tranche_exit_unmet`, 2 `closed_without_closure_review`; 35 P1: 20 `mandatory_artefacts`, 15 `unpublished_declared_output`), all `rework`, expire 2027-02-18; strict gate is a **ratchet**, not zero | `docs/evidence/conformance-baseline.json` |
| `run_step` scenario keys | 0 of 3,311 per the 2026-12-25 audit — plumbing exists (`migrations/0120`, `definition.rs:233-239`, `scheduler.rs:97-98`), the count needs live `work.json` (**UNVERIFIED** here) | — |

Checker defects, fail-opens and wiring found (all VERIFIED in code):

- **Two doors disagree on `scope_coverage`**: `claim_truth.py:1295` rejects it as static while
  `verify-project.py:145,2790` classifies it behavioural — T2/T13/T16 are green in verify-project
  and UNPROVEN in the ledger.
- `claim_truth.project_proof_problems:1652` does not require `scope_coverage`, so T10 is PROVEN
  while today's verify-project would red it.
- **Sequencing fail-open**: `issue_contract.active_tranche:1650` returns `None` with 0 or >1
  authorised tranches; `sequencing_gaps:2077-2079` returns `[]`; the audit's sequencing rules
  (`audit-programme-conformance.py:992,1040,1194`) return early. G3's
  `wbs_accepted_without_verified_dod` is therefore inert.
- **`verify-project.py --all` is not run in any CI job.** The 75 project-acceptance receipts are
  written by `verify-project.py` (`:2645,3196`) but never regenerated in CI; the behavioural
  sub-receipts have no producer; `verify-claims --check` re-validates only PROVEN project rows
  (today T10) through `project_proof_problems` (`verify-claims.py:1383` — freshness, behavioural
  receipt, closure truth, scenario runs). The verifier's rules ARE fixture-tested in CI
  (`design-pack.sh:567-576` VPB.1–8, `merqi_ci_evidence_pin.sh` PIN.1/2,
  `verify_claims_proof.sh` CLAIMPROOF.1–4); the 75 real manifests/receipts are not re-run.
- **Unwired checkers that exist**: `scripts/verify-viability.py` (the only caller of
  `verify-project.py --all`, `:268-279`), `scripts/ci/tests/t0_record_manifests.sh` (per-manifest
  offline re-run), `scripts/ci/t20_ci_evidence.py` + `t20_behavioural.sh` + `t20_acceptance_gate.sh`
  (T20's CI-run-log route, not `ci-evidence.json`), `check-remediation-plan.py --check`,
  `check-development-project-deliveries.py --check`. Wired: `closure-open-items.py --check` via
  `scripts/ci/tests/t17_gate.sh:73` (design-pack DATA line 456); `check-tranche-exit.py` into the
  governed act (`scripts/programme-record.py:392`) and design-pack DATA — it checks receipt
  **freshness** at the tranche boundary, not G1–G9.
- **No G1–G9 evaluator exists anywhere**: the only enumeration is a test
  (`scripts/ci/tests/programme_remediation_decisions.sh:48`); `board.py`'s G1–G12 are issue-board
  structure rules; `check-tranche-exit.py` checks only that each member's latest receipt is green
  and fresh at the snapshot `git_sha`.
- G6 has no "no open card or run" check; G8 has no "tranche review recorded before the state moved"
  or "prerequisite FULLY DONE" rule; **G9 has no per-project benefit-measurement check** (only a
  global baseline check in `P0.toml`).
- G7 compares a CI pin to the data snapshot sha, not the merge SHA: `--merge-sha` exists
  (`verify-project.py:4611`) but no manifest passes it, so it falls back to the snapshot `git_sha`
  (`verify-project.py:2475-2488`).

### 1.5 Repo health at the baseline (statuses as of 2026-12-27T16:37Z)

- **`ci-public` push on main is "success" by skip**: `merge_proven=true` skips `design-data`,
  `checks-fast`, shards and the rest on push main (`ci-public.yml:482`).
- **`design-pack-publish` (push main) is red** on three data checks: `verify-claims.py --check`
  (T10 receipt stale against the installed snapshot `4b68fda4a1`), `choice_analysis.sh`
  (`AssertionError (12,15)`), `arch_capability_reconcile.sh CU0.2` (24 vs 22 capabilities; C-11
  DEFERRED). Any non-generated PR whose `ci-public` run starts after `e33e2d909c` reached main
  (13:51:48Z) fails `design-data` (2) on `r04_catalogue_adoption.sh R04.1/R04.2` and (3) on
  `arch_capability_reconcile.sh CU0.2` (#4228, #4233, #4257). The six green non-generated PRs
  (#4224, #3847, #4222, #3837, #3841, #4230) show `design-data` green only because their latest
  run predates 13:51:48Z; their results are stale against main.
- **Issue #4235** (main design-data red after #4163) is open and **not DoR-ready** ("Tranche 0 is
  planned"). Its fix is **PR #4255** (open, MERGEABLE, mergeStateStatus BLOCKED; 16 checks pass;
  `verify-key` and `checks-fast` fail on pandoc exit 64 rendering its new
  `docs/evidence/architecture-preliminary/r04-capability-catalogue-adoption/README.md`;
  `checks-shard` 1–8 still running at 16:36Z). #4255 does not touch the T10 / `choice_analysis` /
  `studio_roadmap REM.2` reds — those need a second fix (PR #4228 claims them, but is itself red on
  its own seed test `keybind_gap_superseded_fixes::seed_status_1…` and on the main red).
- Scheduled reds: **project-board** (no `PROJECT_BOARD_TOKEN`; run 52115719371), **acceptance**
  (latest schedule 52115625724 at 13:28Z failed on `contexts: 'image' is in_progress, not
  completed on 4424e411b6f8` — the scheduled run races main's push run; live probes `/health`,
  `/health/ready`, `/design/` return 200/401; the 503/404 lines are self-test fixtures; red on most
  scheduled runs since at least 2026-12-10; 12-26 passed contexts+probes then failed later on
  `the study figures are fresh`).
- **Open PRs (15 stable + 1 transient at 2026-12-27T16:37Z — re-run `gh pr list` before acting):**
  - *In flight:* #4255 (the #4235 fix; BLOCKED on its new README.md pandoc failure, 8 shards running).
  - *Green and mergeable:* #4232 (OD-49 REMED → 86 projects / 321 WPs), #4225, #4224 (ADR 0044
    branch model), #4223 (independent), #4222, #4219, #4189, #3847 (ADR 0043 gate wiring), #3841
    (WBS needs edges, typed acceptance, definition jobs), #3837 (`wp/**` preflight, CI budget) —
    `design-data` results predate `e33e2d909c` on main.
  - *Green but stale:* #4230 (seed re-baseline targets the 80/294 plan; the plan is 85/310, 86/321
    after #4232).
  - *Red:* #4233 (walk: missing `WALK_*` CI config + own verify-key failures + main red), #4228
    (main red + own seed test), #4220 (CONFLICTING/DIRTY).
  - *Transient:* a rotating `automation/issue-registry-*` PR (#4259 at 16:37Z; #4254 closed
    16:27:50Z, #4257 closed 16:36:32Z, unmerged; red on the main `design-data` reds; rotates ~10 min).
  - Contested overlaps: #4224↔#3847 (7 files), #4224↔#3837 (3), #4228↔#4222 (9), #4255↔#4228 (2),
    #4224↔#4228 (3). #4232 and #4223 are independent of the others.
- Delivery pipeline that exists: 10 registered hooks; nine required contexts; live merge-queue
  ruleset is **HEADGREEN / build-1** (live ruleset 27178695 — `03-DELIVERY.md:915-925` is stale);
  GitHub rulesets for `project/**` and `tranche/**` are already live without a `branch-model`
  context. ADR 0043 doc + `work_package_lineage.py` + project board exist on main. The ADR 0044
  hierarchy is already enforced on main by the claim-gate hooks (`block-unissued-pr.py`, landed
  #4200 = 4424e411b6; `CLAUDE.md`) and `block-unready-claim.py` loads `work_package_lineage.py`;
  what is missing on main is the ADR 0044 doc file, `branch_model.py`, the `branch-model` job, the
  `wp/**` preflight trigger and the PR-contract/conformance-audit wiring (PRs #4224, #3837, #3847).
- Issue #4179 (BREC-1.1) is stale: the register was re-anchored by #4151 and `checks-fast` passes
  on non-generated PRs; the issue is still open.

## 2. Question 2 — major code parts still to be created, and what each depends on

**Key:** A = programme record, B = evidence/acceptance, C = delivery engine, D = repo/CI unblock.

### 2.1 Table

| # | Part | State at `e33e2d909c` | Where it belongs | Depends on | Can start now? |
|---|---|---|---|---|---|
| **A1** | **Genesis tranche authorisation** — governed `planned → authorised` for tranche 0 under an approved `tranche.reopen` gate | **MISSING** (no path at all) | `crates/store/src/spine.rs:2595-2755` (`reopen_tranche_tx` or new action), `crates/actions/src/spine/mod.rs:3973`, tests `crates/actions/tests/tranche_reopen.rs` | no code dependency; apply needs the gate + owner decision | **Yes** |
| **A2** | **Work-package cards for 310 WPs** — a governed bulk/backfill way to create the card and record `card_id` | **PARTIAL** — single-node path exists (`cards.create` with `meta.wbs_node_id`, `board/cards.rs:664-672`; `wbs.update` accepts `card_id`, `spine/mod.rs:1934-1941`); only bulk/backfill is missing (0/310 WPs carry `card_id`) | new action / backfill (mirror `scripts/ci/wp_anchor_issues.py`); `pm/mod.rs:916-920` | none for the action; scope baselines also need the approved charter gate per project (gap `prerequisite-charter-gate`, `pm/mod.rs:883-888`) | **Yes** |
| **A3** | **Archive an active/unstarted project** (gap `surface-archive-active-row`) — or drop it after DEC-PROBES registers the 3 rows as projects | **MISSING** (`projects.archive` accepts only `closed`, `board/projects.rs:1916-1924`) | `crates/actions/src/board/projects.rs` | decision only | **Yes** |
| **A4** | **Plan/seed/A4 alignment** — redo seed re-baseline on the current plan (#4230 stale), regenerate the A4 recording plan on the current plan sha, apply REMED (#4232), and land the A4 apply/decision | **PARTIAL** — #4232 green; #4230 stale; A4 recording plan stale (`3186791d…` vs `147ed845…`). Apply prerequisites (recording-plan gaps): `prerequisite-charter-gate`, `prerequisite-tranche-change-ref` (CR-A4-01), `prerequisite-owner-acceptance`, `benefit-project-unresolved-B1` (T18 or T2), `benefit-profile-missing-B8`, `benefit-link-incomplete-B8-LIVE-GEMBA-01a21bf7` — owner/BCM decisions | `seed/programme.json`, `seed/programme-definition.json`, `docs/evidence/architecture/a4-recording-plan-2026-12-26.json` | #4255, #4232, A6 merge; then regenerate | After #4255/#4232 |
| **A5** | **Land the open green governance PRs** (not new code) | **IN PRs**: #3841 (WBS needs edges + typed acceptance + definition jobs), #3847 (ADR 0043 gate wiring), #4224 (ADR 0044 branch model), #3837 (`wp/**` preflight + CI budget) | — | merge order: #3847 → #4224 → #3837; #3841 mostly independent; #4224↔#3847 share 7 files | Merge when main green |
| **A6** | **A4 re-baseline recorder defect fixes** (#4176) — gate freshness, typed `depends_on`, retire read-back, `benefits.unlink` gate, unrecorded WBS node | **OPEN** (issue #4176, claimed, not-ready) | `scripts/programme-rebaseline-record.py` + tests | none | **Yes** |
| **B1** | **Scenario runner + `scenario-runs/v1` producer** — execute a WP's `@verify` scenarios at HEAD and write `docs/evidence/rework/<KEY>/scenario-runs.json` (with real executed tests, not anchor greps) | **MISSING** (3 receipts exist, written by hand; commands are offline anchor checks) | new `scripts/ci/scenario_runs.py` or a `verify-project.py` subcommand | manifests with `[[scenario]]`; installed snapshot `manifest.json`; `git rev-parse HEAD` | **Yes** |
| **B2** | **Manifest backfill** — `evidence_class`, `[[scope]]`, `[[scenario]]`, `scope_coverage` check for the 72 manifests lacking them | **MISSING** (3/75 have it) | `acceptance/programme/<KEY>.toml` | approved scope baselines for full coverage; T0's manifest can start now (and its 13 meta scenarios must be re-authored or dropped — close plan P2.1) | **Yes** |
| **B3** | **Live-probe producer** — `live-probe/v1` (`proven: true`, read_back, snapshot sha) for manifests with a live surface | **MISSING** (0 receipts, 0 live scenario rows) | new `scripts/ci/live_probe.py` | live surface + scratch-tenant credential (live probes `/health` return 200 today) | Offline part **yes**; live blocked |
| **B4** | **CI-evidence pin producer + merge-SHA comparison** — write `ci-evidence.json` from a successful run at the implementation merge SHA; stop comparing it to the data-snapshot sha | **MISSING** producer; existing check compares to snapshot sha (`verify-project.py:2475-2488`; `--merge-sha` exists at `:4611` but no manifest uses it) | new `scripts/ci/ci_evidence_pin.py`; fix `verify-project.py:2406-2488`, `claim_truth.py:1374-1384` | a green CI run at the merge SHA | **Yes** (producer code); a real receipt needs a green CI run at the merge SHA |
| **B5** | **Wire the checkers into CI** — `verify-project.py --all` at the snapshot (via `verify-viability.py` or direct); `check-remediation-plan.py --check`; `check-development-project-deliveries.py --check`; `t0_record_manifests.sh`; T20's `t20_ci_evidence.py` route | **MISSING** (none run in a workflow) | `scripts/ci/design-pack.sh` DATA list / `ci-public.yml` policy job | B1–B4 so a run can be green | After B1–B4 |
| **B6** | **Gate repairs** — (a) `scope_coverage` two-door disagreement; (b) `project_proof_problems` requires `scope_coverage`; (c) fail-closed sequencing (report `unprovable`, not `[]`); (d) G6 open-card/run check + gate `projects.close`; (e) G8 tranche-review-order + prerequisite FULLY DONE rules; (f) G9 per-project benefit-measurement check | **MISSING/PARTIAL** — exact lines in §1.4 | `scripts/ci/claim_truth.py:1295,1652`; `scripts/ci/issue_contract.py:2077-2079`; `scripts/audit-programme-conformance.py:992,1040,1194` (+ new rules); `scripts/verify-project.py` new checks; `scripts/programme-record.py:392` | (a)/(b) a decision on whether `scope_coverage` is behavioural; (c)/(e) need a unique authorised tranche to bite; (d)/(f) need the snapshot's `work.json`/`msp.json` | **Yes** (code), bites after A1 |
| **B7** | **Regenerate receipts and the claims ledger** at the installed snapshot | **DATA** — 64 stale receipts, ledger stale against `4b68fda4` | `docs/evidence/rework/*.json`, `docs/evidence/claims.json` (`verify-claims.py --build`) | B1–B6, A4 | After B1–B6 |
| **B8** | **G1–G9 evaluator + conformance strict gate** — build the nine-gate evaluator (none exists today); run `audit-programme-conformance.py --strict --fail-on P0,P1` in CI; land #3736 (U3.2 WP DoR + scenario verification); clear the 52 accepted gaps | **MISSING** (no evaluator; strict not in CI; 52 accepted) | `scripts/ci/design-pack.sh` / `ci-public.yml`; new evaluator + `scripts/audit-programme-conformance.py` | B1–B7 + A1 | **Yes** (evaluator code); strict gate after B1–B7 |
| **C1** | **Delivery `RunExecutor` kind** — take a bound work-package run through implement → test → PR → (gate) merge → receipt; register in both registries | **MISSING** — only `procedure` (refuses) and `internal_agent` (one draft document) exist | `crates/actions/src/executor/` + `crates/domain/src/executor.rs:182-193` | a decision: external `coding` service vs an in-repo workspace; a binding/release anatomy with grants | **Decision first** — the decision can be taken now; building waits on it |
| **C2** | **Card-type → development process start wiring** — start the seeded `development_*` process when a card is moved/assigned | **MISSING** (`cards.move` starts no run) | `crates/actions/src/board/` (`cards.rs`, `delivery.rs`) | card-type → process selection rule; process publish path | **Yes** |
| **C3** | **Delivery tool grants** — `verify.command` grants, any `github.*` op in a release, and a release that grants tools on a bound delivery run | **PARTIAL** — 39 coding grants in seed; 38 recorded applied live (1 report-only agent skipped), incl. all `development_*`; `github` write on `backend_engineer`; process agents reach them through `tools.call` with no release-grant narrowing (`run_step` passes `release: None`). Missing: `verify.command` grants, any `github.*` op, and a release granting tools on a bound delivery run (only `backend_engineer` grants three `coding.*` ops) | `seed/processes/**`, `seed/toolkits/{coding,github}.json`, `seed/organisation.json` | C1 decision; the external `coding` service (not in this repo) or an in-repo replacement | After C1 decision |
| **C4** | **Agent step → delivery evidence bridge** — turn the agent's output into `development_projects.record_step`/`close` | **MISSING** (`internal_agent` only `documents.compose`/`ladder.apply_draft`) | `crates/actions/src/executor/internal_agent.rs` or a new executor step | C1 | After C1 |
| **C5** | **Work-package PR/merge actions** — a caller of the GitHub write methods for a work package | **MISSING** for work packages (exists for content/blog/site; gateway actions exist) | `crates/actions/src/integrations/github.rs`, gateway | GitHub credential path; C1 | **Yes** (actions), wired by C1 |
| **C6** | **Task execution model** — task→card link and run FK, or tasks always materialised as cards | **MISSING** (data-model change) | migrations + `board/tasks.rs` | product decision that tasks are executable | Decision first |
| **C7** | **Tranche/programme driver** (optional) — sequence projects within a tranche, advance a tranche unattended | **MISSING** (nothing sequences; `cadence::tick` drafts from an approved plan only) | new worker job / executor | A1, C1 | After A1/C1 |
| **D** | **Immediate repo/CI unblock (not new code)** — land #4255 (fix its new r04 README.md pandoc exit 64 first) + the T10/`choice_analysis`/REM.2 fixes; merge the green PR cluster in conflict-aware order. **Owner acts:** A4 signature, tranche-0 `tranche.reopen` gate + distinct approver, closure/review gates, benefit measurements, Projects-capable token. **Operational fixes:** `WALK_*` CI config, `PROJECT_BOARD_TOKEN` | **OPEN** | — | — | **Now** |

**The 13 A4 recording-plan gaps → §2 mapping:**

| Gap | Mapped to |
|---|---|
| `registry-tranches-reopen` | stale — closed by #3780 (`tranches.reopen` is registered on main, `spine/mod.rs:3973`) |
| `surface-authorise-planned-genesis` | **A1** |
| `surface-archive-active-row` | **A3** |
| `surface-wbs-dependency` | **A5** (#3841, WBS needs edges) |
| `surface-programme-definition-jobs` | **A5** (#3841, definition jobs) |
| `prerequisite-charter-gate` | owner/governance act (approved charter gate per project) + **A2** prerequisite |
| `prerequisite-work-package-card` | **A2** |
| `prerequisite-approval-distinct` | owner act (distinct approver on contracts and baseline gate) |
| `prerequisite-tranche-change-ref` | owner/BCM decision (CR-A4-01 change register item) |
| `prerequisite-owner-acceptance` | owner act (A4 signature / `--decision-ref`) |
| `benefit-project-unresolved-B1` | owner/BCM decision (T18 or T2) |
| `benefit-profile-missing-B8` | owner/BCM decision (baseline/target/method + owner job UUIDs) |
| `benefit-link-incomplete-B8-LIVE-GEMBA-01a21bf7` | owner/BCM decision (all five levels) |

### 2.2 Ordering

```
D:  #4255 (main design-data green) + T10 / choice_analysis / REM.2 fix
      → #4232 (REMED: 86 projects / 321 WPs) → redo #4230 (seed re-baseline) → regenerate A4
      → owner signs A4; requests + distinct approver approves the tranche.reopen gate
A1: genesis authorisation action (can start now, in parallel) ──┐
                                                                ▼
      tranches.reopen tranche 0 → authorised  (owner act) → tranche 0 is the single active tranche
                                                                │
B1–B4, B6, A2, A6 (can start now, in parallel): scenario runner, manifest backfill,
      live-probe (offline part), CI pin, gate repairs, WP cards (A2), A4 recorder defects (A6)
      [B5 after B1–B4; B7 after B1–B6; B8 after B1–B7] ──┤
                                                                ▼
      T0: scope baseline + behavioural scenarios executed at HEAD + receipts + closure review
      + distinct-approver closure gate + benefit B5 post-transition measurement
                                                                ▼
      G1–G9 green for T0 (evaluator = B8) → check-tranche-exit.py (receipt freshness only)
      → `tranches.review` continue
                                                                ▼
      tranche 1 authorised
```

- **Critical path to the first closed project (T0):** D (#4255 → #4232 → seed/A4) → A1 → owner
  authorisation → B1–B4/B6 + T0 manifests/baseline → T0 closure → G1–G9 (B8).
- **Parallel, no owner act:** A1, A2, A3, A6, B1, B2 (T0 first), B3 (offline part), B4, B6, B8
  (evaluator code), C2, C5, C1's design decision (the decision can be taken now in parallel;
  building C1 waits on it).
- **Blocked on an owner act or an operational fix outside the code:** owner acts — A4's apply
  (A4 signature + `--decision-ref`), `tranche.reopen` gate + distinct approver, tranche-0
  authorisation itself, closure/review gates, benefit measurements, Projects-capable token;
  operational fixes — `WALK_*` CI config, `PROJECT_BOARD_TOKEN`.
- **Blocked on a product decision:** C1 (external `coding` service vs in-repo workspace), C6 (are
  tasks executable at all).

## 3. What this means in one line per audience

- **Can I trust a green CI run today?** No: for any PR run started after `e33e2d909c` reached main
  (13:51:48Z) `design-data` is red, and the sequencing rules fail open when no tranche is
  authorised.
- **Can conveyor deliver work by itself?** No. It can run a bounded agent step, draft a document
  on a card, and dispatch coding jobs/tools to the external `coding` service; a Claude Code
  session (or a human) still does claim → code → test → PR → merge.
- **What is the single unblock?** Land the main-green fix (#4255 + T10/choice_analysis), then build
  A1 (genesis authorisation) — without it the programme cannot start any project. In parallel,
  build the three receipt producers (B1/B3/B4), the gate repairs (B6) and the G1–G9 evaluator (B8)
  — without them "done" cannot be evidenced.

## 4. Corrections to the 2026-12-27 close plan (measured at `e33e2d909c`)

| Plan said | Measured |
|---|---|
| 76 manifests in `acceptance/programme/*.toml` | **75** (3 with `[[scope]]`: T2, T13, T16) |
| all 89 receipts stale at `72c77c5a`/`3d38a377` | 89 JSON files in `docs/evidence/rework/`; **75** are `project-acceptance/v1` receipts (53 green / 22 red); 11 at `3d38a377` (10 green, T12 red), 64 stale; CI's installed snapshot is `4b68fda4a1` and T10 is stale against it |
| #4235 "lane-start only, no PR yet" | **PR #4255 is open** (MERGEABLE, BLOCKED; 16 pass; `verify-key` + `checks-fast` fail on pandoc exit 64 on its new r04 README.md; 8 shards running at 16:37Z) |
| "3 scenario-runs … all at snapshot 3d38a377" | true, and they pass the checker — but their commands are offline anchor checks, not executed tests (T16 receipt `limitations`; `t1_t2_declared_rules.sh:23-25`) |
| all 14 tranches planned (live) | true of the **A3 plan**; the seed says 17 (1 authorised) and the committed snapshot says 18 (2 authorised, 16 closed) — three sources disagree |
| G9 "FAIL — no per-project gate" | correct: no per-project check exists (only a global baseline check in `P0.toml`) |
| G5 "52 accepted P0/P1 gaps" | correct — and strict is a **ratchet** over that baseline, not zero |
| `03-DELIVERY.md` (stale) said: merge queue ALLGREEN/build-3 | live ruleset is **HEADGREEN / build-1**; `03-DELIVERY.md:915-925` is stale |
| #4232/#4228/#4224 open | #4232, #4225, #4224, #4223, #4222, #4219, #4189, #3847, #3841, #3837 green (design-data stale); #4230 stale; #4233, #4228, #4220 red; transient `automation/issue-registry-*` PR (#4259 at 16:37Z, rotating ~10 min); #4255 BLOCKED (pandoc exit 64 + 8 shards running) |

## 5. Evidence commands

```bash
# baseline
git -C <tree> rev-parse HEAD
# plan / seed / A4
sha256sum docs/plans/architecture/a3-remediation-plan.json
python3 -c "import json;d=json.load(open('docs/plans/architecture/a3-remediation-plan.json'));print(len(d['projects']),len(d['tranches']),sum(1 for t in d['tranches'] if t['state']=='planned'))"
# manifests / receipts / claims
ls acceptance/programme/*.toml | wc -l ; grep -l '\[\[scope\]\]' acceptance/programme/*.toml | wc -l
find docs/evidence -name scenario-runs.json -o -name live-probe.json -o -name ci-evidence.json
python3 -c "import json;r=json.load(open('docs/evidence/claims.json'))['rows'];from collections import Counter;print(Counter(x['verdict'] for x in r))"
# gates (verify-claims --check is GREEN here: no installed snapshot; T10 red needs 4b68fda4a1)
PYTHONDONTWRITEBYTECODE=1 python3 -I scripts/verify-claims.py --check --allow-absent-snapshot
PYTHONDONTWRITEBYTECODE=1 python3 -I scripts/check-remediation-plan.py --check
PYTHONDONTWRITEBYTECODE=1 python3 -I scripts/closure-open-items.py --check
# repo health (read-only)
gh run list --branch main --event push --limit 20 --json name,conclusion,headSha,createdAt
gh run list --workflow design-pack-publish.yml --branch main --limit 3 --json name,conclusion,headSha,createdAt
gh pr list --state open --limit 50 --json number,title,headRefName,statusCheckRollup
```

## 6. Not verified here

- Live Postgres row counts (no DB connection): tranche states, WBS rows, cards, runs, receipts in
  any tenant; whether a live `tranche_review` row already includes a `continue` review of tranche 0.
- Whether the live deployed record is the pre-reset snapshot (`3d38a377`) or the post-reset
  `4b68fda4` (which exists on unmerged branch `origin/issue/3840-u2-post-reset-ledgers` and is what
  CI installed) — the two disagree on projects/tranches.
- Whether PR #4255's `checks-shard (1)–(8)` pass and whether #4255 alone clears all of
  `design-data` (the `verify-key`/`checks-fast` failure is known: pandoc exit 64 on its new r04
  README.md).
- Whether the external `coding` service exists and implements `coding.*` / `github.*`, whether
  `CONVEYOR_EXTERNAL_CODING_URL` is configured in any deployment, and whether the live tenant's
  applied grants match `docs/evidence/agent-wiring/role-text.json` today (evidence dated 2026-12-23).
- The 2026-12-25 audit's live figures (`0 of 3,311 run steps with scenario_keys`, `1 of 83 projects
  fully done`, etc.) — the live `work.json` is not committed; pairwise PR merge cleanliness.
