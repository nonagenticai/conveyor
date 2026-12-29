# Architecture buildout — shared-lane state ledger

**Lane:** `lane/architecture-buildout` · **Worktree:** `.worktrees/architecture-buildout` (under the
conveyor repo)

**Operating mode (owner direction 2026-12-21):** systematic build-out over multiple sessions, using
agents with their specific skills, in this one shared worktree; **no push and no GitHub/live-state
write until the owner approves**. All work is signed local commits. Full plan:
`~/.claude/plans/investigate-which-parts-of-linear-prism.md`.

## Session protocol

1. Read this file and `NEXT-SESSION.md`. `git status` must be clean. `git fetch origin` (read-only).
2. Pick the next pending, unblocked WP below. Dispatch the named agent/skill; one WP per slice.
3. Run the WP's harness scenarios + `bash scripts/ci/early-gate.sh`; record command + exit + SHA
   here; commit signed locally (`~/.claude/scripts/commit-with-retry.sh`).
4. Independent read-only audit (`validator-deep`) over the WP diff before moving on.
5. End of session: handoff block below (DONE / NEXT / NOT THIS LANE / BLOCKED) + the deferred
   checks that need a push or live access. Never push, never open a PR or issue.

## Phase 0 — adopt wave 1 into the shared lane (done 2026-12-21)

| Step | Result |
|---|---|
| `git fetch origin`; `origin/main` | `43bce1c4f7`; lane behind 0 after merges |
| Merge `issue/3146-pf1-v5-principles` (`98f1001cb4`) | `15b4b1c1c7` — clean, signed off |
| Merge `issue/3147-capability-domains` (`bd6757c1dd`) | `17305e66a3` — clean, signed off |
| Fix merge interaction: registry internal count 1092→1093 (`capabilities.portfolio`) via `scripts/check-registry-invariants.py --root . --write` | `4415f1e382` |

Migrations now present: `0232_capability_domain_vocabulary` (#3147), `0233_trace_link_meta`,
`0234_authoring_materialisation` (main) → **next free id is 0235**.

### Baseline verification (at `4415f1e382`, local static only)

| Check | Result |
|---|---|
| `bash scripts/ci/early-gate.sh` | OK (exit 0) |
| `arch_pf1_v5.sh` PU1.1–PU1.5 (#3146) | 5/5 PASS |
| `arch_capability_catalogue.sh` CU1.1–CU1.12 (#3147) | 12/12 PASS (CU1.12 after `4415f1e382`) |
| `artefact_metadata_enforcement.sh` METAENF.1–2 (#3152) | 2/2 PASS |
| `plateau_profile_extension.sh` PLAT.1–2 (#3115) | 2/2 PASS |
| `table_c_artefacts.sh` TABC.1–4 (#3116) | 4/4 PASS |
| `out_catalogue_edges.sh` OUTG.1–3 (#3119) | 3/3 PASS |
| `arch_kpi_heatmap_view.sh` KPI.1–3 (#3121) | 3/3 PASS |
| `preliminary_agent_roles.sh` PREAG.1–2 (#3156) | 2/2 PASS |
| `bash scripts/ci/tests/check-principles.sh` + `scripts/ci/check-principles.py --root .` | OK (AP-01…AP-33) |
| `python3 scripts/check-skills.py --check` | OK (35 skills, 4 agents) |
| `python3 scripts/check-migration-ledger.py --check` | OK (230 migrations) |

**Deferred until the owner approves a push / live checks:** Rust compile and lint
(`preflight.yml`), migration execution, API/integration tests, Playwright, any live probe.
No local cargo compile. Static harnesses prove source shape, not runtime.

## Work-package log

### WP-1 — #3153 governance baseline (P1/P2/P3 done locally 2026-12-21)

| Slice | Commit | Summary |
|---|---|---|
| P1 | `bb8637bf92` | Design Board charter prepared (live-pending), PR-ARCH-11…14 procedures drafted, publication evidence prepared, board draft test, `governance_followup.sh` GOVP.1 |
| P2 | `3879ceccca` | `architecture_contract` trace end (19), contract-chain link at approval, Phase-G live `statement_of_intent` enforcement + `architecture_soi_missing`, T9/SPEC §4.3 phase alignment, GOVP.2 |
| P3 | `92eb8b972e` | migration `0235_waiver_review_calendar.sql`, store lifecycle wiring (plan→do→check→act), dashboard read-back, tests, prepared live waiver evidence, GOVP.3 |
| Audit fixes | `65b24756a3` | `validator-deep` PASS-WITH-FINDINGS: fixed SoI error precedence in `advance_phase_tx`, `lineage.rs` `architecture_contract` arms + loader, PR-ARCH-11/13 SoI conditions, owner/requester wording, stored `plan` stage + completed-row read, `views.rs`/`v2.js` trace-end & SoI text; harness strengthened to catch regressions |

Verification at `65b24756a3` (local static only): `governance_followup.sh` GOVP.1/2/3 = 0/0/0;
`arch_trace_ends.sh` CU2.1–6 = 0; `governance_integration.sh` GOV.1–4 = 0;
`preliminary_agent_roles.sh` PREAG.1–2 = 0; `artefact_metadata_enforcement.sh` METAENF.1–2 = 0;
`check-registry-invariants.py --check` = 0; `check-migration-ledger.py --check` = 0;
`check-data-architecture.py --check` = 0; `check-skills.py --check` = 0; `early-gate.sh` = 0;
`cargo fmt --all -- --check` = 0; `git diff --check` = 0. Governance-posture check
(`governance-manager`): READY — no invented authority/membership/approvals, all prepared evidence
live-pending, waiver rules unchanged, migration additive with forced RLS.

Known deferred / notes: `served-spec.lock.json` must be regenerated via the CI `served-spec-lock`
artifact or a sanctioned `cargo-guard` build because the `trace_links.create` description changed
(no local compile, no push); `capability_envelope.sh` ENV-STUDIO-2 is a known pre-existing failure
(gitignored design-pack assets); `.claude/skills/architecture-board-operation/SKILL.md` is stale
(rule file, owner-applied); `list_review_calendar_tx` inner-joins `project`; live owner/Board acts
(Design Board open/convene, PR-ARCH-11…14 publication, waiver/SoI live receipts) pending.

### WP-2 — #3154 maturity/skills hardening + #3155 RCDA procedures & runway (done locally 2026-12-21)

| Slice | Commit | Summary |
|---|---|---|
| #3154 | `099a219409` | `architecture.assessments_remove` (destructive, approval-gated, duplicate-group check; mirrors regenerated to 1198 actions), `maturity_plan` behavioural tests, prepared dated target plan, migration `0287_skill_assessment_links.sql` (composite `job_catalogue` FK NOT VALID, `owner_role` default `architect`), `skills_assess` validation, `maturity_skills_hardening.sh` MSH.1/MSH.2 |
| #3155 | `8a68d20315` | PR-ARCH-09 (RCDA decision cycle) + PR-ARCH-10 (architecture runway) drafted (14 procedures/96 steps/55 scenarios), prepared publication evidence, `architecture_runway.rs` integration test + prepared backlog evidence, `rcda_procedure_publication.sh` RCDAP.1/RCDAP.2 |
| Audit fixes | `efb56a9d1d` | `validator-deep` PASS-WITH-FINDINGS: live clauses (recorded target plan, tenant publication, tenant backlog read-back) explicitly marked `live-pending` and not claimed; `architecture.assessments_remove` grant added to role `architect` (seed/organisation, role-agents, role-text receipt); case-insensitive job matching + trimmed role echo; below-baseline milestone fixed |

Verification at `efb56a9d1d` (local static only): `maturity_skills_hardening.sh` MSH.1/MSH.2 = 0/0;
`rcda_procedure_publication.sh` RCDAP.1/RCDAP.2 = 0/0; `rcda_practice.sh` RCDA.1/2 = 0/0;
`governance_followup.sh` GOVP.1/2/3 = 0/0/0; `arch_maturity_skills.sh` MAT.1/SKL.1 = 0/0;
`arch_trace_ends.sh` CU2.1–6 = 0; `preliminary_agent_roles.sh` PREAG.1–2 = 0; `artefact_metadata_enforcement.sh` = 0;
`governance_integration.sh` GOV.1–4 = 0; `check-registry-invariants.py --check` = 0 (1198 actions);
`check-migration-ledger.py --check` = 0 (232 migrations); `check-data-architecture.py --check` = 0;
`check-skills.py --check` = 0; `check-agent-wiring.py` = 0; `early-gate.sh` = 0; `cargo fmt --check` = 0.

Known deferred / notes: live clauses of MSH.1 (dated target plan recorded via Board-gated
`architecture.maturity_plan`), RCDAP.1 (`procedures.publish` through human review gate) and RCDAP.2
(tenant runway backlog read-back) remain `live-pending`; `served-spec.lock.json` refresh pending
(also covers `assessments_remove` and `owner_role`/`job_key` output fields); walk-census freeze
deferred until served-spec refresh; `.claude/skills/architecture-rcda/SKILL.md` stale (rule file,
owner-applied); Rust compile/runtime tests pending preflight/CI.

### WP-3 — #3157 ADM phase coverage gaps D/E/H/A (done locally 2026-12-21, session 2)

| Slice | Commit | Summary |
|---|---|---|
| WP-3 | `b304db96a1` | `05-model/ADM-PHASES.md` + `ADM-PHASE-ARTEFACTS.json` + `check_adm_phases.py` + `scripts/ci/tests/adm_phase_coverage.sh` ADMC.1–3: Phase D technology baseline (18) / target (12) + `technology_standards` catalogue (20 `TS-01…TS-20`); Phase E COA reconciliation `COA-N1…N6` (all 6 explicit GAP, sourced) + `gap_analysis` (G-01…G-12) + `candidate_solutions` (COA-01…07); Phase H 7 change triggers + change unit `CHG-01` + `architecture_change_request`/`architecture_requirement` + prepared `request_for_architecture`; Phase A prepared SoAW (live-pending approval, no approval claimed), `stakeholder_map` 8 entries (edges GAP-01, none invented), `requirements_catalog` 22 entries (RQ-01…14 + CON-01…08); `ARCHITECTURE-VISION.md` §8 rows, `TRACEABILITY.md` GAP-01/03/05 resolutions; model untouched (143/217/4) |
| Audit fixes | `2d2c394271` | `validator-deep` PASS-WITH-FINDINGS: entry-level source grounding (versions/paths verified against cited files, negative fixtures for tampered TS-02/TECH-B-03 and wrong sources); migration ids corrected to 0232/0233 (C-U4/DU4 not landed); SoAW scope corrected for R-17 trace meta + 32-kind profile count; AP-01…AP-33 citations allowed (retired ids refused); CT-01 reworded from T9 §4.4/SPEC_V2 §8.1; exact harness counts relaxed to populated minimums where the Gherkin allows |

Verification at `2d2c394271` (local static only): `adm_phase_coverage.sh` ADMC.1/2/3 = 0/0/0;
`out_catalogue_edges.sh` OUTG.1–3 = 0; `check_adm_phases.py` = 0; `check_package.py` = 0;
`check_model.py` = 0; `build_package.py` = 0 (33 manifest entries, 31 documents);
`early-gate.sh` = 0; `check-migration-ledger.py --check` = 0; `check-data-architecture.py --check` = 0;
`check-principles.sh` = 0; `git diff --check` = 0.

Known deferred / notes: everything in ADM-PHASES.md is prepared package content — live
`architecture_artifact`/contract rows, Board decisions and approvals are owner/Board acts
(live-pending); 24 explicit gaps `ADM-{D,E,H,A}-GAP-*`; `check_adm_phases.py` pins the current
model counts (143/217/4) — update when a later WP (C-U9) changes the model; #3157 GitHub issue
remains open `status:blocked` until the lane is pushed and its blockers closed.

### WP-5 — #3117 DB-truth remainder + #3120 P-series compliance re-key (done locally 2026-12-21, session 3)

| Slice | Commit | Summary |
|---|---|---|
| WP-5 | `007922bd15` | `docs/evidence/architecture-preliminary/`: `build-programme-seed-archive.md` (DBT.2a: `scripts/build-programme-seed.py` absent, deleted `5a7d02ddd5` #782, no script runs on retired artifacts, re-point targets), `db-truth-remainder-prepared.md` (DBT.2b: `business_capability` NOT dropped — gated on DU4 #3165 after one release, `capability.code` tenant-unique 0020, next free migration 0237), `prepared-issues/r04-capability-catalogue-adoption.md` (DBT.4: 22 `C-01…C-22`, 21 active, `C-11` DEFERRED; held — owner approval required, not opened), `p-series-refactor/` 18 written reports + `reports.json` (REF.1, derived from committed reviewed-record snapshot) + `prepared-issues/refactor-*.md` 18 issue bodies (REF.2, held, no waiver); harnesses `db_not_seed_refactor.sh` DBT.2/DBT.4 and `p_series_refactor_reports.sh` REF.1/REF.2 with negative fixtures |
| Audit fixes | `888f580c63` | `validator-deep` PASS-WITH-FINDINGS (major by design: GitHub adoption/opening held): README/reports.json state scan scope truthfully (no old AP/DP/PF-1 v4 citations found; REF.1 fails if one appears); stale-id coverage assertion from cited range + negative fixture; DBT.2 dynamic git/migration measurements; DBT.4 name/domain checks against committed catalogue + negative fixtures |

Verification at `888f580c63` (local static only): `db_not_seed_refactor.sh` DBT.2/DBT.4 = 0/0;
`p_series_refactor_reports.sh` REF.1/REF.2 = 0/0; `early-gate.sh` = 0; `check-principles.py --root .` = 0;
`check-migration-ledger.py --check` = 0; `check-data-architecture.py --check` = 0; `check_package.py` = 0;
`git diff --check` = 0.

Known deferred / notes: **held pending owner approval** — opening the R-04 adoption issue and the 18
REF.2 refactor issues on GitHub (drafts in `docs/evidence/architecture-preliminary/prepared-issues/`);
REF.1's "live" review set derived from the committed snapshot only — re-verify `architecture_compliance_review`
rows against a live DB export before REF.2 issues are opened (live-pending); the `business_capability`
drop stays with DU4 #3165; no migration/Rust change in this WP.

### WP-6 — #3137 ADM phase gate and Preliminary approval (done locally 2026-12-21, session 4)

| Slice | Commit | Summary |
|---|---|---|
| WP-6 | `8531239383` | Shared gate rule `evaluate_phase_gate`/`evaluate_design_gate_g` drives `advance_phase_tx` and snapshot `phase_progress` (mandatory sets, contract, Phase-G review/waiver/SoI, Phase-H outcome); case-insensitive Preliminary; subject-bound board decisions for adopted profile, contracts and principles catalogues; non-stub board validation; maturity plan `wbs_node(kind='milestone', meta.assessment_id)`; nine lowercase phase nodes materialised once on every create/reconcile path; advance requires approved `architecture.phases_advance` approval and accepts node with evidence; new `t9_adm_phase_gate.sh` ADMP1.1–ADMP3.2 + prepared evidence under `docs/evidence/architecture-preliminary/t9-phase-gate/` |
| Audit fix 1 | `4681886cda` | `validator-deep` FAIL: removed schema additions (`ApproveArtifactIn.board_decision_id`, `PhaseAdvanceOut.approval_id`) so `served-spec.lock.json` stays valid (approval still enforced, id via envelope); fixed non-stub board fixtures (`meetings_binding.rs` and others); updated web screen + `apps/web/e2e/adm.spec.ts` + walk callers; stub guard covers all governance kinds; baseline count test + real ADMP1.2 negative fixture; shared profile order and phase-node blocking helpers; snapshot reports `architecture.board_problems` / `principles_catalogs_missing_board_decision`; `reconcile_adm_phases_tx` + CLI `conveyor migrate --tenant <slug> --reconcile-adm-phases` + prepared backfill evidence; omit null `meta.assessment_id`; restored `@verify=arch-snapshot-join.1/.2` |
| Audit fix 2 | `4ec072183e` | Second `validator-deep` round: walk `shell.js` approval message branched by action kind (destructive wording preserved); snapshot `node_blocks = earlier_blocked || (node_present && !node_accepted)`; `get_profile_tx(None)` uses shared `ADOPTED_PROFILE_ORDER`; cancelled-node tests; parity 200 advance restored; doc comment fixed; `validator-fast` follow-up PASS |

Verification at `4ec072183e` (local static only): `t9_adm_phase_gate.sh` ADMP1.1–ADMP3.2 = 0 (8/8);
`early-gate.sh` = 0; `cargo fmt --all -- --check` = 0; `node --check` walk JS = 0;
`governance_followup.sh` GOVP.1/2/3 = 0; `governance_integration.sh` GOV.1–4 = 0;
`arch_maturity_skills.sh` MAT.1/SKL.1 = 0; `check-migration-ledger.py --check` = 0;
`check-data-architecture.py --check` = 0; `check-registry-invariants.py --check` = 0;
`check-skills.py --check` = 0; `check-principles.sh` = 0; `check-t9-adm-gate.py --self-test` = 0;
`git diff --check` = 0.

Known deferred / notes: **Rust compile/lint + runtime tests PENDING preflight** (new tests listed in
WP-6 report: `snapshot_measure.rs` phase_progress/baseline/preliminary/review/phase-node/maturity
cases, `togaf_architecture_phases.rs`, `architecture_phase_review.rs`, `togaf_profile_gates.rs`,
`architecture_board.rs`, `architecture_gates.rs` cancelled/out-of-order, `meetings_binding.rs`
fixtures, web `adm.spec.ts` Playwright pending built app); no migration added; live acts prepared
only — subject-bound Board decision for adopted profile/principles catalogue, stub-board
repair/retire, duplicate maturity baseline repair, phase-node backfill via
`conveyor migrate --reconcile-adm-phases` (all owner/Board acts, live-pending); stale doc comment
at `crates/store/src/architecture.rs:4659` "named on the call" (cosmetic).

### WP-7 — #3150 C-U0 capability definition reconciliation + framework map (done locally 2026-12-21, session 5)

| Slice | Commit | Summary |
|---|---|---|
| WP-7 | `37bc6cce63` | `docs/SPEC_V2.md` §0.2/§8.2/D79 one definition (`capability`), two usages, no `business_capability` catalogue claim; `capability-model.md` projection of live catalogue C-01…C-22 (C-11 DEFERRED, 7 L1 domains); `programme-architecture.md` §4 seven L1 domains as seeded defaults + five §0.2 delivery areas; `current-state.md`/`future-state.md`/`service-catalogue.md` cleaned; `seed/output-standard.json` concept `business_capability` → table `capability`; `framework_targets.rs` assertion; `safe_work_items.rs` comment test (no `business_capability` runtime query); `scripts/check-data-architecture.py` re-point; `crates/actions/src/proof/programme.rs` SPEC_V2_SHA256 re-pin; new `scripts/ci/tests/arch_capability_reconcile.sh` CU0.1–CU0.5 |
| Audit fixes | `6654702889` | `validator-deep` PASS-WITH-FINDINGS + `validator-fast` PASS: check-data-architecture rules fixed (`capability` inference + legacy `business_capability` delivery override until DU4 #3165) and harness checks real `context_for`; wording fixed to decided target (21 active once C-U1 #3147 lands) and legacy table truth; `capability-resource-map.mmd` (C-01…C-22 across 7 domains) and `capability-envelope.mmd` (7 L1 domains vs 5 delivery areas) regenerated + SVGs + embedded JS copies; harness CU0.2 scoped to catalogue section with base-row negative fixture; SPEC_V2 digest re-pinned to `f307f880…` |

Verification at `6654702889` (local static only): `arch_capability_reconcile.sh` CU0.1–CU0.5 = 0 (5/5);
`early-gate.sh` = 0; `cargo fmt --all -- --check` = 0; `check-data-architecture.py --check` = 0 (300 tables) and
`--self-test` = 0; `check-registry-invariants.py --check` = 0; `check-skills.py --check` = 0;
`check-principles.sh` = 0; `check-output-standard.py` = 0; `bpmn_model_language.sh` (SPEC_V2 digest pin) = 0;
`out_catalogue_edges.sh` OUTG.1–3 = 0; `db_not_seed_refactor.sh` DBT.2/DBT.4 = 0; `check_package.py` = 0;
`check-migration-ledger.py --check` = 0; `git diff --check` = 0.

Known deferred / notes: Rust tests edited (`framework_targets.rs`, `safe_work_items.rs`) — compile/runtime
pending preflight; `business_capability` table remains until DU4 #3165 (no migration/drop here);
pre-existing unrelated red `coding_live_presence.sh` on untouched `coding_jobs.rs` sha pin.

## Queue

| WP | Issues | Status | Notes |
|---|---|---|---|
| WP-1 | #3153 (with #3152 done) | **done locally** (`bb8637bf92`, `3879ceccca`, `92eb8b972e`, `65b24756a3`) | see log above; live acts pending owner |
| WP-2 | #3154, #3155 (#3156 done) | **done locally** (`099a219409`, `8a68d20315`, `efb56a9d1d`) | see log above; live clauses pending owner |
| WP-3 | #3157 (#3119 done) | **done locally** (`b304db96a1`, `2d2c394271`) | see log above; live rows/approvals pending owner |
| WP-5 | #3117, #3120 | **done locally** (`007922bd15`, `888f580c63`) | see log above; GitHub issues held pending owner approval |
| WP-6 | #3137 | **done locally** (`8531239383`, `4681886cda`, `4ec072183e`) | see log above; Rust compile/runtime pending preflight; live acts prepared only |
| WP-7 | #3150 | **done locally** (`37bc6cce63`, `6654702889`) | see log above; Rust compile/runtime pending preflight |
| WP-4 | #3115/#3116/#3121 verification | baseline PASS | re-run after later merges if touched |
| WP-8 | #3151 (+#3111 BA1.1–BA1.2) | **done locally** (session 6, `3d04145e01`, `8221cfb4fd`, `97c6977cbd`) | audit round 2 PASS-WITH-FINDINGS; live validate/publish/traceability/RACI live-pending; BA1.3 → WP-14 |
| WP-9 | #3159 | **done locally + pushed** (`55e8c4f817`, `8654d233c7`, `9d006b6263`, `6e66ade798`) | audit round 2 PASS-WITH-FINDINGS; preflight `50981686367` green for `6e66ade798`; served-spec/walk census/live acts pending |
| WP-10 | #3160 | **done** (`86d71e4ee2`, `ef1760f7a8`, `5210326c91`; preflight `50989074148` green for `5210326c91`) | validator-deep round 2: all round-1 findings closed; only blocking gate is the stale `served-spec.lock.json` (needs built binary/CI artifact; push/PR held) |
| WP-11 | #3161 | **done locally** (15 files inside merge commit `8989f08cc2` swept by a concurrent session's `git add -A`; harness `2a5fa1aade`; audit fixes `aa54ea8759`, `bb27366b2b`) | validator-deep round 1 PASS-WITH-FINDINGS → round 2 FAIL (fixture + content bypass) → all fixed in `bb27366b2b` (valid v5 catalog fixtures, unconditional content check, snapshot parity runtime tests); PU3.1–7 = 0 each; Rust compile/runtime pending preflight (push held) |
| WP-12 | #3162 | **committed by the concurrent session** (`38932b3617`) — audit/verification pending | `strategy-architect` skill, viewpoints (`profile_viewpoints.rs`), allowlist tests, `arch_strategy_architect.sh` CU7.1–4, `CLAUDE.md` Roles row (owner-applied) |
| WP-13…WP-15 | #3163, #3164(+#3111), #3165 | pending | model chain, order per `NEXT-SESSION.md`; **next: verify WP-12 then WP-13 #3163** |
| P3 | #3182, #3183, #3185, #3067; #3184/#3186 needs-human | pending | GAP-01…GAP-14 folded into WP-3/WP-8, source-grounded only |
| M-A | tenant A strategy + brand content (merqi M8) | pending | local content + harness; live authoring + person approval are owner acts |
| M-B | acceptance receipts M8/M4/W1/BLOG/M5A–C/M5V/C1; missing M4 verify docs | pending | evidence only; mark live-pending truthfully |
| M-C | Wave D D1–D3, D5–D6 | pending | D2 blocked by other worktrees' blog fixes; live runs wait for bridge + approval |

**Do not touch:** other sessions' worktrees/branches — blog fixes #3248, #3250, #3273, #3274,
#3275; #2441; #2417.

## Session handoff (2026-12-21, session 5)

- **DONE (local commits only):** WP-7 `37bc6cce63`, `6654702889` (#3150 — C-U0 capability
  definition reconciliation, SPEC §8.2/D79, framework map re-point, diagrams, `arch_capability_reconcile.sh`
  CU0.1–CU0.5; `validator-deep` PASS-WITH-FINDINGS then `validator-fast` PASS).
  Cumulative this window: WP-3 `b304db96a1`/`2d2c394271`, WP-5 `007922bd15`/`888f580c63`,
  WP-6 `8531239383`/`4681886cda`/`4ec072183e`, WP-7 `37bc6cce63`/`6654702889`, plus ledger commits;
  all local static gates green; `validator-deep` audits and fixes done for each WP.
- **NEXT (this lane):** WP-8 — #3151 C-U9 programme Motivation/Strategy model core (COA-01…07,
  VS/ST, 21 capabilities, AP-01…AP-33) + #3111 BA1.1–BA1.2; `arch_programme_model_core.sh` CU9.1–CU9.3.
- **NOT THIS LANE:** blog fixes #3248, #3250, #3273, #3274, #3275 (own worktrees); #2441, #2417;
  #3184/#3186 human signatures; #3067 separate closure unit.
- **BLOCKED / PENDING APPROVAL:** push + `preflight.yml` compile verdict; `served-spec.lock.json`
  refresh (needs built binary/CI artifact; covers WP-1 `views.rs` description, WP-2 new action and
  output fields); walk-census freeze; PR creation; GitHub claim labels/comments; #3120 opening
  issues; #3183 live seed; tenant-A live authoring/approval; Wave D live runs; live clauses of
  WP-1/WP-2 (Design Board open/convene, procedure publication PR-ARCH-11…14 and PR-ARCH-09/10,
  waiver/SoI live receipts, dated target plan recorded, tenant runway backlog read-back).

## Preparation for the next session (2026-12-21, prep pass)

Captured while wave-1 gates were running; no code changes, no push, no live write.

- `docs/plans/architecture-buildout/PROGRAMME.md` — verified live programme record: Tranche 17
  `01a29281-cf55-7e8a-82bb-903f1b6a28e5` (number 17, "Tranche 17 — Architecture buildout",
  state `planned`, v1), five ARCH projects (all `draft`, `project_not_active`), 11 milestones
  and 28 work packages parented to them and mapped to 29 issues (incl. #3158 on P2.M1.1 and
  #3067 on P5.M2.2). Gaps: #3182, #3183, #3185, #3186 attach to no work package; no
  project-brief outputs; tranche authorisation + project activation owned by #3184
  (`status:needs-human`: governed `tranches.review` `continue` on tranche 16, then
  `projects.activate` for the five).
- `docs/plans/architecture-buildout/WP-08-PREP.md` — executable work order for the next
  session (WP-8: #3151 C-U9 + #3111 BA1.1–BA1.2): precondition audit on the lane tree (all
  five blockers present), deliverables and model conventions, harness scenarios, stale
  issue text to amend at claim, and the 7 risks/open questions.
- **Baseline reconciliation to do FIRST next session** (measured 2026-12-21): lane behind
  `origin/main` by 9 (`79fceed790`); renumber lane migrations
  `0232_capability_domain_vocabulary.sql` → `0237` and `0235_waiver_review_calendar.sql`
  → `0238` (main holds 0232 `tenant_service_endpoint_v2` and 0235 `slot_sync_outbox`), keep
  `0287_skill_assessment_links.sql`; next free = `0239`; update the ledger and every literal
  listed in WP-08-PREP.md §4.
- Both new docs reword retired data-principle citations so `check-principles.py`,
  `early-gate.sh` and `arch_pf1_v5.sh PU1.1/PU1.5` are green at this commit.

## Session 6 (2026-12-21, evening) — reconciliation, lane push, #3184 live path, WP-8, held issues

Owner decisions this session (2026-12-21): (D1) push `lane/architecture-buildout` (no PR) so
`preflight.yml` compiles; (D2) two models under the 256 KiB cap + machine-checked JSON RACI;
(D3) programme anchor in `model.meta`, DB anchor live-pending C-U4 #3159; (D4) open the 19 held
GitHub issues and drive #3184 now through the governed path.

### Lane reconciliation + push

| Step | Result |
|---|---|
| Merge `origin/main` `79fceed790` into the lane | `debf0e6587`; migrations renumbered over main's: `0232_capability_domain_vocabulary.sql` → `0237`, `0235_waiver_review_calendar.sql` → `0238`, kept `0236`; ledger vector 232 tenant service endpoint v2, 233 trace link meta, 234 authoring materialisation, 235 slot sync outbox, 236 skill assessment links, 237 capability domain vocabulary, 238 waiver review calendar; next free 0239; `s07_schema.rs` `IN_FLIGHT_GAPS` emptied |
| Harness expectations fixed for the renumber | `9cf4071672` (GOVP.3 ledger (238, …); DBT.2 highest 0238 / next free 0239) |
| First lane push (`9cf4071672`) preflight | **failed** — clippy `-D warnings` in `conveyor-store`: needless_lifetimes + 2× type_complexity in `crates/store/src/architecture.rs` |
| Clippy fix | `3cc49cbe36` — elided lifetime on `first_unaccepted_phase`; `GateArtifactRow` / `GateContractRow` aliases; pushed; preflight run for `3cc49cbe36` pending at this commit |

### #3184 — tranche 17 authorised, five ARCH projects activated (live)

Branch `issue/3184-tranche17-activation` (claim `90f1f3a413`), worktree
`.worktrees/issue-3184-tranche17-activation`, commit `1eb17b210f`, merge `66e94bc1ea`
(`origin/main` `15557e2f08`). Live evidence: `docs/evidence/architecture-buildout/t17-activation/`
(27 files + `journal.md`). Acts: `documents.compose` + `documents.publish` of the Tranche 16
review (`01a29a56-7c1e-765f-a5d1-26d1741f3d59`, published 2026-12-21T20:41:58Z);
`approvals.request` + `approvals.decide` as `conveyor-approver` (via the human-actor HTTP
route, requester = service actor) for gate `tranches.review` target
`tranche/01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6/review` (approval `01a29a57-271d-75c8-8639-a1a6319da09e`);
`tranches.review` continue on tranche 16 → tranche 16 `closed` v3, tranche 17 `authorised` v2
`authorised_at 2026-12-21T20:42:25.957917Z`, `authorisation_review_id
01a29a57-6339-7860-bf80-284235ea0fd9`; `projects.activate` ×5 → all `active` v3, `start_state:
started`; WBS intact 11 milestones / 28 work packages / 0 unparented. Harness
`scripts/ci/tests/tranche17_activation.sh` T17ACT.1–T17ACT.3 = 0/0/0. PR pending.

### WP-8 — #3151 C-U9 + #3111 BA1.1–BA1.2 (committed on the lane, `3d04145e01`)

`docs/architecture/programme/models/programme_strategy.archimate.json` (224,245 bytes ≤ 262,144;
156 elements: 33 principle `ap-01…ap-33` v5 shape, 21 capability `c-01…c-10`, `c-12…c-22`
(`c-11` absent), 7 course_of_action, 17 value_stream (3 streams + 14 stages st-01…st-14),
10 driver, 8 stakeholder, 22 requirement, 12 goal, 4 outcome, 8 assessment, 14 resource;
230 relationships; 4 views; programme anchor in meta); `docs/architecture/programme/models/business_layer_raci.json`
(`business-layer-raci/v1`: BR-39/BR-40 new roles, 21 active capability rows each one A + ≥1 R,
C-18…C-22 A seats, C-11 absent); `BUSINESS-ARCHITECTURE.md` §3 BR-39/BR-40 + §3.3 RACI table,
§13 records BA1.1/BA1.2 landed locally, BA1.3 deferred to WP-14; `business_hld.archimate.json`
one-line update; package docs/MANIFEST rebuilt; harnesses `arch_programme_model_core.sh`
CU9.1–CU9.3 = 0/0/0 and `business_layer_extension.sh` BA1.1–BA1.2 = 0/0.

Gates at `3cc49cbe36`: early-gate 0; check-migration-ledger 0 (234); check-data-architecture 0
(302 tables); check-registry-invariants 0 (1198); check-principles 0; check-skills 0;
model-artefacts CONVEYOR-STRATEGY 0; check_business_model 0; check_package 0; cargo fmt --check
0; git diff --check 0. `validator-deep` audit of WP-8 requested (verdict pending in this
commit). Live validate/publish/traceability/RACI results stay live-pending (preflight is the
compile verdict).

### Held GitHub issues opened (owner-approved D4)

R-04 capability catalogue adoption → **#3298** (parent #3117); 18 REF.2 compliance-review
refactor issues → **#3299–#3316** (parent #3120), one per written report (S06…T19F). Prepared
files updated with `opened_issue`, `reports.json` opened map, `prepared-issues/README.md`
opened table; REF.2 and DBT.4 harnesses assert the opened state (both 0); linked from #3120
and #3117. Commit `1beb939beb`. The issue-dor workflow applied `status:not-ready` to the
19 opened issues (their prepared bodies carry the R-03 report format, not the four-heading
unit contract) — a unit contract must be authored before any of them is claimed.

### WP-8 audit + compile fixes (session 6, after `3d04145e01`)

- `validator-deep` over `9cf4071672..3d04145e01`: **PASS-WITH-FINDINGS** — content grounded
  (156/230/4 = draft 143/217/4 + 13 AP; AP-21…33 match catalogue.v5.json; 21 capabilities match
  `capability_catalogue.rs`; ST-14 composition/flow only; no retired ids/bindings); findings:
  CU9.2 programme-anchor check conditional and `tranche_id` unchecked (Medium), names/draft edges
  only key-checked (Low), a no-op loop in the BA1.1 harness (Low), dirty shared worktree.
- `8221cfb4fd` (shared worktree, concurrent WP-8 pass): closes the audit findings — extends the
  Business layer model (162→164 elements, br-39/br-40) and RACI JSON, hardens both harnesses
  (anchor/tranche-id checks + negative fixtures, source-name and edge checks), rebuilds the
  package docs/MANIFEST. Re-ran: CU9.1–3 = 0/0/0; BA1.1–2 = 0/0; early-gate 0; check-principles
  0; check_package 0; check_business_model 0; model-artefacts 0; cargo fmt --check 0.
- Preflight `50896782618` for `3cc49cbe36` failed on E0382 in
  `crates/store/tests/architecture_board.rs` (is_conflict consumed the results before the assert
  message) → `8e8af09533` fixes it with `matches!` on the reference; lane pushed to
  `8e8af09533`; preflight `50898475727` pending.

- **Preflight green**: preflight `50899924140` for `cf01df34bb` = **success** (workspace compile +
  clippy `-D warnings` across store/actions/server/… on the hosted runner — the lane's
  accumulated WP-1…WP-8 Rust changes compile). `cf01df34bb` = clippy allow on `migrate()`
  (too_many_arguments 8/7); earlier lane preflight reds and their fixes: `3cc49cbe36`
  (store clippy needless_lifetimes/type_complexity), `8e8af09533` (architecture_board test E0382).

### Handoff (session 6)

- **DONE**: lane reconciliation + push (`debf0e6587`, `9cf4071672`, `3cc49cbe36`); #3184 live
  path + harness (`1eb17b210f`, `66e94bc1ea`); WP-8 (`3d04145e01`); 19 held issues opened +
  evidence (`1beb939beb`).
- **NEXT (this lane)**: resolve the `validator-deep` WP-8 findings if any; confirm preflight
  for `3cc49cbe36` green; then **WP-9 — #3159 C-U4** join anchors (migration 0239), strict
  `campaign.create`, `campaign.get|list`, `arch_strategy_join.sh` CU4.1–CU4.8.
- **NOT THIS LANE**: blog fixes; #2441/#2417.
- **OPEN / BLOCKED**: #3184 PR (gate-affected at `66e94bc1ea` running; open PR when green);
  preflight `3cc49cbe36`; live clauses of WP-1/WP-2/WP-8 (validate/publish/traceability/RACI).

### WP-8 audit round 2 (2026-12-21, session 7) — closed

- `validator-deep` round 1 on `9cf4071672..3d04145e01`: **FAIL** — BA1.1 "C-U9/C-U6 include
  the Business-layer elements" unmet (Phase B model unchanged, br-39/br-40 not elements, no
  capability × stage matrix in JSON, harness did not assert the destination) + minors
  (element `meta.source`, relationship triple equality, brittle exact pins, catalogue↔model
  identity, conditional anchor check, "WP-8a" jargon).
- `8221cfb4fd` closes them: `business_hld.archimate.json` 164/318/5 (br-39/br-40
  business_role elements + 4 source-stated edges), `business_layer_raci.json` gains
  `capability_stage_matrix` (21 active rows, C-11 absent, ST-14 excluded), programme model
  `meta.business_layer` split reference, both harnesses hardened with negative fixtures,
  package docs/checkers/MANIFEST rebuilt. `97c6977cbd` fixes the three round-2 nits
  (token-boundary section citations, split-model floor 164).
- Round 2 `validator-deep` on `9cf4071672..8221cfb4fd`: **PASS-WITH-FINDINGS** (all seven
  round-1 findings fixed; only 3 nits — 2 fixed in `97c6977cbd`, the third (`:674` fixture
  traceback) does not reproduce; `ba11_errors` handles a missing `capability_stage_matrix`
  key cleanly).
- Verification at `97c6977cbd` (local static only): `arch_programme_model_core.sh`
  CU9.1–3 = 0/0/0; `business_layer_extension.sh` BA1.1–2 = 0/0; `early-gate.sh` = 0;
  `check-principles.py --root .` = 0; `check_package.py` = 0; `check_model.py` = 0;
  `check_business_model.py` = 0; `check_kpi_heatmap_view.py` = 0; `model-artefacts.py
  --check --project CONVEYOR-STRATEGY` = 0; `adm_phase_coverage.sh` ADMC.1–3 = 0;
  `arch_kpi_heatmap_view.sh` KPI.1–3 = 0; `arch_capability_reconcile.sh` CU0.1–5 = 0;
  `out_catalogue_edges.sh` OUTG.1–3 = 0; `table_c_artefacts.sh` TABC.1–4 = 0;
  `plateau_profile_extension.sh` PLAT.1–2 = 0; `check-data-architecture.py` = 0;
  `check-migration-ledger.py` (234) = 0; `check-registry-invariants.py` = 0;
  `check-skills.py` = 0; `cargo fmt --check` = 0; `git diff --check` = 0.
- Live-pending (never claimed): `models.validate`/`models.publish`/`content_hash`,
  `models.traceability`, live `programme_id` anchor (C-U4 #3159), tenant attribution at
  runtime, live `raci_assignment` rows, Rust compile/runtime (preflight; no local compile).
- **Next: WP-9 — #3159 C-U4** join anchors (next free migration 0239), strict
  `campaign.create`, `campaign.get|list`, `arch_strategy_join.sh` CU4.1–CU4.8.

### WP-9 — #3159 C-U4 strategy/architecture join anchors (done locally 2026-12-21, session 8)

Base: merged `origin/main` `15557e2f08` into the lane (`62dfb4b408`). Implementation by a
`general-purpose` agent with `bdd-delivery` / `solution-architect` / `programme-architect`;
audit by `validator-deep` (read-only).

| Slice | Commit | Summary |
|---|---|---|
| WP-9 | `55e8c4f817` | `migrations/0281_strategy_architecture_join.sql` (expand-only: `UNIQUE (tenant_id, id)` on programme/project/portfolio, nullable anchors + tenant-composite FKs/CHECKs/partial indexes on `model`/`strategy_set`/`campaign`, composite `model_project_fk`, no backfill/RLS change/new table) + `crates/store/src/migrate.rs`; 7 data-catalogue columns in `data-entities.json`/`data-architecture.md` (+ er-canonical.mmd, architecture.js); `strategy.set_create`/`set_get` optional `programme_id`/`portfolio_id` anchors returned, foreign-tenant/dual refused no-row; strict `campaign.create` (`strategy_set_id`, `course_of_action_element_id`, `programme_id`, `project_id`) validating tenant-owned anchored set, published `course_of_action` element in the model's frozen revision, tenant programme/project, writing `campaign → model_element` `realises` trace link atomically; NEW `campaign.get`/`campaign.list` with joins + derived lead counts (no stored columns); registry mirrors (`actions.json`, registry.rs, parity_http_mcp.rs, api lib); tests `strategy_join.rs`, `campaign_join.rs`, updated `campaign_lead.rs`; harness `arch_strategy_join.sh` CU4.1–CU4.8 |
| Audit fixes | `8654d233c7` | `validator-deep` round 1 **FAIL** → fixed: `campaign_join.rs` stored-count assertion no longer trips on `accountable_seat` (exact names/suffixes); `qualified` count reads the authoritative latest `lead_qualification` row (`band='qualified'`, `ORDER BY created_at DESC, id DESC LIMIT 1`) not intake JSON, with proof test; CoA join LATERAL filters `e.kind='course_of_action'` and published-revision `content->'elements'` membership (later goal edge cannot shadow), with tests; harness CU4.7 hardened with negative fixtures |
| Audit nit | `9d006b6263` | `cu47_errors` asserts the latest-qualification `LIMIT 1` + ordering; two-qualification latest-wins test added |

- `validator-deep` round 2 (over `55e8c4f817..8654d233c7`): **PASS-WITH-FINDINGS** — all
  round-1 findings fixed; remaining medium was this STATE entry; nit (LIMIT 1 needle/test)
  closed in `9d006b6263`.
- Verification (local static at `9d006b6263`): `arch_strategy_join.sh` CU4.1–CU4.8 = 0 each;
  `early-gate.sh` = 0; `check-migration-ledger.py --check` = 0 (235 migrations);
  `check-data-architecture.py --check` = 0 (302 tables/3747 columns); `check-registry-invariants.py
  --root . --check` = 0 (1200 actions); `check-principles.py` = 0; `check-skills.py --check` = 0;
  `cargo fmt --all -- --check` = 0; `git diff --check` = 0; `db_not_seed_refactor.sh` DBT.2/DBT.4 =
  0/0; `arch_trace_ends.sh` CU2.1–6 = 0.
- Accepted notes: the `db-truth-remainder-prepared.md` renumber note (highest 0239 / next free
  0240) is **required** by `db_not_seed_refactor.sh` DBT.2 (lines ~131/133), not an
  out-of-scope edit.
- Deferred / live-pending (never claimed): Rust compile/clippy and runtime tests
  (`strategy_join`, `campaign_join`, `campaign_lead`) pending `preflight.yml`;
  `served-spec.lock.json` refresh pending (new/changed action schemas need the built binary;
  `ci-public.yml` served-spec-lock check reds until the artifact is committed);
  `proof/classification/probe-results.json` svc-31.2 digests pending witness run;
  live DB migration execution; `er-canonical.*.svg` not re-rendered (mmdc/Chrome).
- Follow-up recorded: `model.programme_id`/`portfolio_id` columns have no action reader/writer
  yet (out of #3159's P1–P4 contract) — the `models.*` anchor surface is **C-U6 (#3164)**
  ownership (WP-14).
- **Next: WP-10 — #3160 C-U5** `benefits.trace` read and `benefit_link` text-ref resolution
  (`arch_benefits_trace.sh` CU5.1–CU5.5).

### Handoff (session 8)

- **DONE (local commits only on `lane/architecture-buildout`, 6 ahead of origin/lane, not pushed):
  `15557e2f08`→`9d006b6263`** — origin/main merge (`62dfb4b408`), WP-9 #3159 C-U4
  (`55e8c4f817`, `8654d233c7`, `9d006b6263`).
  *(Superseded 2026-12-22: the lane was pushed; `origin/lane/architecture-buildout` is at
  `da94beca2e` — see session 9 below.)*
- **NEXT (this lane)**: WP-10 — #3160 C-U5 `benefits.trace` + `benefit_link` resolution.
- **NOT THIS LANE**: blog fixes; #2441/#2417; #3184 PR (its own worktree).
- **OPEN / BLOCKED**: push + preflight compile/runtime tests; `served-spec.lock.json` refresh;
  PR creation (one lane PR per owner direction); all live acts (migration execution, approvals,
  tenant-A authoring).

### Session 9 (2026-12-22) — measured state and follow-up fixes

Measured at session start (read-only; no push, no live write):

| Item | Measured |
|---|---|
| Lane HEAD at session start | `86d71e4ee2` — WP-10 #3160 initial commit (another active session; not reviewed here) |
| `origin/main` | `ed29d98bfa` (`#3293 prompt management follow-up: context manifests, destructive discard gate and SPEC 7.7 alignment (#3294)`) |
| `origin/lane/architecture-buildout` | `da94beca2e` — **the lane is pushed** (session-8 handoff "not pushed" is stale); the other session committed `da94beca2e` (WP-10 preflight clippy + validator-deep audit findings) on top of `86d71e4ee2` and pushed it |
| Preflight `50981686367` for `6e66ade798` | **success** (confirmed with `gh run view`) |
| Preflight `50983663674` for `86d71e4ee2` | **failure** — `cargo clippy --all-targets -D warnings` in `conveyor-actions`: `crates/actions/src/benefit_trace.rs` collapsible `if` ×5 and `contains_key`/`insert` on `BTreeMap`; closed by `da94beca2e` |
| Preflight for `da94beca2e` | run `50985463575` **queued** at measurement |
| PR #3317 (#3184 activation) | OPEN; `checks-shard (4)` pending at 2026-12-22 check (session-6 handoff recorded it failing) |

Follow-up fixes committed by this session (signed local commit, not pushed):

| Commit | Summary |
|---|---|
| `61bd59295e` | H1 `maturity_skills_hardening.sh` MSH.1 derives the API registry count from `docs/design/data/actions.json` (1201) instead of the stale `1198` literal; H2 `architecture-and-pm-procedures.md` declares `(1201 actions, version 1)`; H6 `t9_adm_phase_gate.sh` ADMP2.2 needle updated to `matches!(&self_refused, Err(ArchitectureStoreError::Conflict { .. }))`; F1/F2 `proof/classification/probe-results.json` svc-31.2 digests refreshed with `probe-record.py` and `proof/classification.json` rewritten; F5 `er-canonical.light.svg` / `er-canonical.dark.svg` re-rendered with `mmdc` from WP-9's `.mmd`, `docs/design/scope.js` `measured_at` `2026-12-22` and capability text `C-01…C-22 (21 active; C-11 deferred)`; minor `capability_domain.rs` comment migration `0237`, T9 doc five tabs, walk `modes.js` / `screens.json` seven domains |

Verification at `61bd59295e` (local static only):

- `maturity_skills_hardening.sh` MSH.1 = 0; MSH.2 = 0
- `governance_followup.sh` GOVP.1/2/3 = 0/0/0
- `rcda_procedure_publication.sh` RCDAP.1/2 = 0/0
- `t9_adm_phase_gate.sh` ADMP1.1/1.2/1.3/2.1/2.2/2.3/3.1/3.2 = 0 each
- `arch_strategy_join.sh` CU4.1–CU4.8 = 0 each
- `python3 scripts/proof/bridge-report.py --check` = 0
- `data_architecture_review.sh` all scenarios = 0 (including DATA-DIA.1); `python3 scripts/check-data-architecture.py --root . --check` = 0
- `node docs/design/scripts/check-data.cjs` = 0; `check-vocabulary.cjs` = 0
- `node docs/design/scripts/check-architecture.cjs` = 1 — pre-existing checkout limitation: `docs/design/data/snapshot.js` is absent (no embedded design pack), so the Model record renders the "published pack is not embedded" placeholder and the "model record names BDD" assertion fails; not caused by this commit
- `bash scripts/ci/early-gate.sh` = 0; `cargo fmt --all -- --check` = 0; `git diff --check` = 0

Remaining open follow-ups:

- `served-spec.lock.json` refresh needs the built binary / CI artifact (covers WP-1 `views.rs` description, WP-2 new action and output fields, WP-9/WP-10 changes); `ci-public.yml` served-spec-lock stays red until committed.
- Walk census/exemptions freeze after the served-spec refresh.
- Model anchors `model.programme_id` / `portfolio_id` reader/writer = **C-U6 (#3164, WP-14)**.
- Live acts: migration execution, approvals, tenant-A authoring/publication (owner/Board acts).
- **Next: WP-11 — #3161 P-U3** (`arch_principles_derivation.sh` PU3.1–PU3.7).

Note: `crates/actions/src/benefit_trace.rs`, `crates/actions/tests/benefits_trace.rs`,
`crates/store/src/benefit_trace.rs` and `scripts/ci/tests/arch_benefits_trace.sh` held the other
active session's uncommitted follow-up WIP at this ledger commit; they were not touched or staged
here.

### Session 10 (2026-12-22) — WP-10 #3160 C-U5 committed, audited, pushed; 19 issues repaired; reds

Owner direction 2026-12-22: continue locally on the lane and build the architecture capability
further, fix issues and problems; the lane PR opens after WP-10; #3160 Q1 answered "every linked
path"; all 19 `status:not-ready` architecture issues repaired to the unit contract this session.

| Commit | Summary |
|---|---|
| `86d71e4ee2` | WP-10 #3160 C-U5: `benefits.trace` action in `crates/actions/src/benefit_trace.rs`; store SELECT-only read module `crates/store/src/benefit_trace.rs`; benefit_link refs resolved at read (capability.code; model element meta key/id/name) or `unlinked[]`; derived campaign lead counts via the campaign.get join; every linked outcome path in deterministic order; registry mirrors 1201; tests `benefits_trace.rs` CU5.1–CU5.5; harness `arch_benefits_trace.sh` CU5.1–CU5.5 |
| `ef1760f7a8` | preflight clippy fixes (let-chains, BTreeMap entry) + validator-deep round-1 FAIL findings closed (determinism compares output; drop unread `PathModel.model_id`; tenant-wide unique fallback for element refs; store doc wording; harness silent negative fixtures + real SQL write probe + code-level needles) |

- Preflight: `50981686367` for `6e66ade798` **success** (WP-9 compiles); `50983663674` for
  `86d71e4ee2` **failure** (clippy 6 findings in `benefit_trace.rs`); `50985463575` for
  `da94beca2e` **failure** (da94beca2e is an empty commit — same tree as `86d71e4ee2`);
  `50987384444` for `ef1760f7a8` queued at hand-off (verdict pending).
- validator-deep on `6e66ade798..86d71e4ee2`: **FAIL** (5 findings) → closed by `ef1760f7a8`;
  round 2 not yet run.
- Local static at `ef1760f7a8`: `arch_benefits_trace.sh` CU5.1–CU5.5 = 0 each; `early-gate.sh` 0;
  `check-registry-invariants.py --check` 0; `cargo fmt --all -- --check` 0; `git diff --check` 0.
- 19 held issues repaired to the four-heading unit contract and validated live:
  `python3 scripts/ci/board.py --contract N` exit 0 for #3298–#3316. Labels: #3298
  `status:ready`; #3299–#3316 `status:blocked` (blocked-by #3146 open); comments on #3120/#3117.
  The committed prepared-issue files are unchanged (REF.2 still reads them).
- PR #3317 (#3184): failed jobs rerun `gh run rerun 50897678995 --failed`; one bounded
  `pr_state.py 3317 --wait 600` = blocked (required context `checks` absent while
  `checks-shard (4)` rerun was in progress). No commit pushed to that branch.
- main red: new issue #3325 (claimed) + branch `issue/3325-lean-model-workflow-scope`
  (worktree `.worktrees/issue-3325-lean-model-scope`, commit `1404117627`): the
  `lean_model_workflow.sh` ordering assertion is scoped to the `checks` job block, self-test
  extended; `lean_model_workflow.sh --self-test` 0 and `early-gate.sh` 0. `gate-affected.sh`
  run at HEAD; PR pending at hand-off.
- Concurrency note: session 9 and 10 ran in the same worktree; session 9 committed
  `61bd59295e` + `771078a546` on top of `da94beca2e`; session 10 committed `ef1760f7a8`.

- **NEXT (this lane)**: wait for preflight `50987384444`; if green run validator-deep round 2
  on `86d71e4ee2..ef1760f7a8`, then the ONE lane PR (owner Q2) from `issue/3151-*`, then WP-11
  (#3161 P-U3).

### Session 11 (2026-12-22) — GitHub issues current, follow-ups opened, studio data refreshed

Owner direction 2026-12-22: use fresh agents to do all follow-up, find pre-existing issues and
improvement opportunities, and ensure GitHub issues and studio.html are up to date for the next
session.

- **Existing GitHub issues brought current** (fresh agent, `gh issue comment/edit`, validated with
  `scripts/ci/board.py --contract-body` / `--contract` / `--dor`): `status:blocked` →
  `status:claimed` on #3117, #3120, #3137, #3150, #3151, #3153, #3154, #3155, #3157, #3159 (the
  lane branch is pushed and owns them); status comments added on #3111, #3115, #3116, #3117,
  #3119, #3120, #3121, #3137, #3146, #3147, #3150, #3151, #3152, #3153, #3154, #3155, #3156,
  #3157, #3158 (absorbed by #3146, kept blocked), #3159 and tracking #3176; Claim blocks and DoD
  evidence rows filled for lane-complete scenarios; stale facts corrected (#3147 migration
  0232→0237 + title; #3159 migration 0239 / next free 0240 + title; closed #3100/#3148/#3149
  refs; `Blocker:` removed where the label left blocked). #3111 stays blocked (BA1.3 waits #3164).
  #3160/#3184/#3185/#3186/#3067/#3182/#3183/#3298–#3316 untouched.
- **New follow-up issues opened** (unit contract validated, `board.py --contract` exit 0):
  #3336 CI-evidence pin path in acceptance manifests; #3337 marketing M-A tenant-A strategy +
  brand content; #3338 `phase_progress` vs `phases_advance` model-bound stale artefacts;
  #3339 migration 0240 tenant-composite `architecture_review_calendar.waiver_id` FK; #3340
  `campaign.create` anchor relations; #3341 `documents.request_publish` M8 gate; #3342 C1
  `C1-baseline-model` vs plan (needs-human); #3344 studio derived-data currency checks +
  registry `edited` trigger; #3345 marketing Wave D D1/D3/D5/D6; #3346 missing merqi acceptance
  verify docs + M5T.5 target + stale M5V receipt.
- **Studio data refreshed** (`22c3509208`, signed local commit, not pushed):
  `docs/design/data/issues.json` 1677→**1727** rows, max #3346, generated_at
  `2026-12-22T06:17:25Z` via `scripts/fetch-issues.sh`; `python3 scripts/build-coverage.py` fixpoint
  `--check` = 0 (75 projects, 34 screens); `check-claims-feed.py` = 0 (3586 rows); `build-v2-coverage.py`
  `--check` = 0 (80 rows); `check-coverage.cjs`/`check-data.cjs`/`check-roadmap.cjs`/
  `check-vocabulary.cjs`/`check-delivery.cjs` = 0; `check-registry-invariants.py --check` = 0
  (1201 actions). `docs/design/scope.js` and `er-canonical.*.svg` already current from
  `61bd59295e`. Open automation PR **#3278** (old `issue-registry` refresh) conflicts with this
  local `issues.json` and should be superseded/closed when the lane merges.
- Note: local `crates/actions/tests/benefits_trace.rs` modification is the other session's WIP,
  untouched. Lane is 1 commit ahead of `origin/lane` (`22c3509208` unpushed, per owner direction).

- **NEXT (this lane)**: finish WP-10 round-2 audit if the other session has not (preflight for
  `ef1760f7a8`/`4044ef7201`), then the ONE lane PR (owner Q2) from `issue/3151-*`, then WP-11
  (#3161 P-U3), WP-12 (#3162), WP-13 (#3163), WP-14 (#3164), WP-15 (#3165), Phase 3 (#3182, #3183,
  #3185, #3067) and Phase 4 marketing (#3336, #3337, #3341, #3345, #3346; M-B receipts; Wave D).

### Session 12 (2026-12-22) — WP-10 closed out; WP-11 #3161 P-U3 implemented; origin/main merged

- **WP-10 close-out**: preflight `50989074148` for `5210326c91` = **success** (lane compiles, clippy
  clean). `validator-deep` round 2 over `86d71e4ee2^..ef1760f7a8` + `5210326c91`: **FAIL** — the
  only blocking finding is the stale `served-spec.lock.json` (1197 operations, missing
  `benefits.trace` invocation, `campaign.get`, `campaign.list`, `architecture.assessments_remove`;
  needs a built binary or the `checks-fast` `served-spec-lock` artifact → deferred while push/PR is
  held). All five round-1 findings genuinely closed. Medium: Rust runtime tests CU5.1–CU5.5 are
  unexecuted (preflight runs fmt/clippy only; PR CI is the runtime gate, held); issue #3160 DoD
  rows / `Claim.HEAD` are GitHub writes, held. Nit: CU5.1 harness checks four mirrors but not the
  lock file (why it is green with a stale lock).
- **Concurrency incident**: at 07:30 local another session merged `origin/main` `ed29d98bfa` into
  this worktree (conflict resolution renumbered the lane migrations: 0239 `skill_assessment_links`
  (origin `github_channel` kept), 0240 `capability_domain_vocabulary`, 0241
  `waiver_review_calendar`, 0270 `strategy_architecture_join`; **next free migration 0271**;
  238 migrations), staged all files with `git add -A` — sweeping the 15 modified WP-11 files into
  merge commit `8989f08cc2` — and ran compiles. The untracked WP-11 harness was committed
  separately (`2a5fa1aade`). All 15 files at HEAD match the WP-11 pre-merge contents byte for
  byte (backup `/tmp/wp11-backup-20261222/`, 16 files).
- **WP-11 #3161 P-U3** (issue baseline stale at `main@540e486060`/20 entries; reconciled to the
  lane's 33-entry PF-1 v5, 308 tables / 3811 columns / 28 core / 13 contexts):
  - P1 (PU3.1–PU3.2): `docs/architecture/p0/models/preliminary_psa.archimate.json` gains B2–B6 goal
    elements and 40 catalogue-sourced `ap-## → B1–B6 goal` derivation edges (all 33 realized);
    both re-authored successor records (`01a2024b-189b-…md` derivation 40 edges, `01a2024b-6fec-…md`
    realization 33 rows) re-pointed to real generators, retired `build-programme-seed.py` removed.
  - P2 (PU3.3): `crates/store/src/architecture.rs` embeds the v5 snapshot hash, adds
    `PrinciplesCatalogMismatch` / `PrinciplesEvidenceMissing` and `validate_preliminary_principles_tx`
    (exact 33 keys AP-01…AP-33, `meta.snapshot_sha256`, approved derivation + realization) called
    in `advance_phase_tx` before `evaluate_phase_gate` for Preliminary; `crates/actions/src/architecture.rs`
    maps both to 422 named defects; five tests in `crates/actions/tests/architecture_phase_review.rs`;
    shared `artifact_extra` fixture in `crates/api/tests/architecture_support/mod.rs`; parity,
    model-artefacts and togaf phase tests updated. No schema/migration/action-contract change.
  - P3 (PU3.4–PU3.5): `docs/plans/architecture/data-architecture-review.md`, `docs/design/architecture/data-architecture.md`,
    `docs/SPEC_V2.md` §0.2, `docs/plans/architecture/current-state.md`, `scripts/ci/tests/data_architecture_review.sh`
    updated to 308 tables / 3811 columns / 28 core / 13 contexts / 238 migrations and coverage.json
    as gitignored build product.
  - P4 (PU3.6–PU3.7): static citation resolution over the committed WP-5 reports/prepared issues
    and `reports.json` (one snapshot entry per `AP-##`, one level per review, #3299–#3316 opened
    under #3120, no waiver); v5 receipt/page/successor assertions in PU3.7.
  - Harness `scripts/ci/tests/arch_principles_derivation.sh` (1033 lines, exec) PU3.1–PU3.7 = 0
    each (re-run by main thread at `2a5fa1aade`). Also 0: `early-gate.sh`, `check-p0-notation.py`,
    `check-principles.py --root .`, `check-data-architecture.py --root . --check` (308/3811/28/13),
    `check-migration-ledger.py --check` (238), `model-artefacts.py --check --project P0`,
    `check-registry-invariants.py --root . --check` (1204), `cargo fmt --all -- --check`,
    `git diff --check`; `arch_pf1_v5.sh` PU1.1–5, `out_catalogue_edges.sh` OUTG.1–3,
    `data_architecture_review.sh` 10/10, package/model checks = 0.
  - Deferred / live-pending: Rust compile + runtime for P2 (preflight pending — push held);
    `validator-deep` WP-11 audit pending; open question whether the live v5 `principles_catalog`
    row carries `meta.snapshot_sha256` (the committed receipt records entries but not `meta`) —
    if absent, Preliminary advance refuses until the row's meta is set or the rule is owner-adjusted.

- **NEXT (this lane)**: WP-12 — #3162 C-U7 `strategy-architect` skill, viewpoints, allowlist tests
  (`arch_strategy_architect.sh` CU7.1–4). Then WP-13 #3163, WP-14 #3164(+#3111), WP-15 #3165,
  Phase 3 (#3182, #3183, #3185, #3067), arch follow-ups (#3338, #3339, #3340, #3336, #3344) and
  Phase 4 marketing (#3337, #3346, #3341, #3336, #3345).
- **NOT THIS LANE**: blog fixes #3248/#3250/#3273/#3274/#3275; #2441/#2417; #3184 PR #3317;
  #3325; any other worktree.
- **OPEN / BLOCKED (owner approval)**: push, preflight, PR, `served-spec.lock.json` refresh,
  walk-census freeze, GitHub claim/DoD/comment writes, all live acts (migration execution,
  approvals, tenant-A authoring/publication, Wave D live runs).

### Session 10 addendum (2026-12-22) — merge-tail state and the lane-PR blockers

- **WP-10 preflight green**: `50989074148` for `5210326c91` = success (clippy -D warnings across
  all targets). `validator-deep` round 2 on `86d71e4ee2..ef1760f7a8` = PASS (all 5 closed).
- **Merge `origin/main` (`ed29d98bfa`) into the lane**: `8989f08cc2`, pushed to
  `origin/lane/architecture-buildout` and `origin/issue/3151-architecture-model-chain`; lane
  migrations renumbered `0239`–`0242`; registry 1204 actions; data-architecture 308/3811;
  package manifest rebuilt; walk census re-frozen 82 routes / 1204 actions; proof
  classification/probe digests refreshed; SPEC_V2 D85 + `SPEC_V2_SHA256` re-pin.
- On top (local only, not pushed — lane remote stays `8989f08cc2`): `2a5fa1aade` (WP-11
  harness), `fff8e4e9ca`, `251123a65a` (session-12 ledger), `d92f1e38ec` (merge-tail refresh:
  claims ledger 3592 rows + 3 UNPROVEN action evidence rows → #2997; residual set 159;
  verify-claims pins 45 arch / 46 destructive / 131 residuals; YAML rationale quotes;
  PROGRAMME-PROGRESS 3592).
- **Lane PR not opened — `gate-affected` check 1b (`design-pack.sh --data`) still refuses.**
  After the `d92f1e38ec` fixes, these were still failing in the REPORT-ALL run over the merged
  tree: `msp_plan_artefacts.sh`, `programme_progress_docs.sh` PROGDOC.7 (`build-docs.py --check`
  / `check-docs.cjs`), `check-gemba-walk-gate.py --check` (RUP-SHORTCUT.6: recorded evidence
  stale because tested walk sources changed — re-run needs Playwright), `design_pack.sh`,
  `closure_reviews.sh`, `closure_item_owner.sh`, `t17_gate.sh`, `standing_gates.sh`.
  `test_verify_claims.py` (54 OK), `action-residuals.py --check`, T0-REC.4 and pandoc pass.
- PR #3343 (#3325): `pr-contract` fixed — `@verify=LEANSW.1–3` tags added in `dd5bb78e72`,
  DoD rows/SHA corrected in the body; auto-merge armed. PR #3317 is CLEAN.

### Session 12 addendum (2026-12-22) — WP-11 audit rounds; WP-12 seen committed

- **WP-11 #3161 `validator-deep` round 1** (`PASS-WITH-FINDINGS`): P1 comprehension confirmed
  independently (40 derivation triples exact vs snapshot, 33 realization rows); findings fixed in
  `aa54ea8759` — (1) accept a v5 catalogue without `meta.snapshot_sha256` via entry-content
  verification, (2) deterministic newest approved non-superseded catalogue selection, (3) shared
  `preliminary_principles_check` used by both `advance_phase_tx` and `snapshot.rs` `phase_progress`,
  (4) `current-state.md` counts corrected (238 migrations, 308 tables, 13 contexts, 28 core,
  295 force-RLS, 13 allowlisted, 216/83/9 lifecycle, 1204 actions / 206 families, coverage
  151/441/57) with PU3.5 asserting them, (5) harness tightened (exact 40 triples, exact migration
  count).
- **Round 2** (`FAIL`): blocking — `accepted_phase_node_gates_phase_progress` fixture seeded an
  approved `principles_catalog` with 0 entries; medium — snapshot parity untested and a
  `meta.snapshot_sha256`-present path skipped content verification. Fixed in `bb27366b2b`:
  `snapshot_measure.rs` helper now seeds the real 33-entry PF-1 v5 catalogue (`axis_a`/`axis_b`/
  statement/rationale/implications/enforcement/category/origin), three new snapshot parity tests
  (mismatch, missing derivation/realization, newest-approved selection), content is ALWAYS
  verified against the snapshot (`axis_b` compared to `short_name`), entry ordering aligned
  (`position, axis_a, axis_b`), `&*artifacts` clippy risk removed, tampered-with-correct-hash
  test added in `architecture_phase_review.rs`. Gates re-run by main thread at `bb27366b2b`:
  PU3.1–7 = 0 each, ADMP1.1–3.2 = 0 each, data_architecture_review 0, early-gate 0,
  check-principles 0, check-data-architecture 0, check-registry-invariants 0, check-p0-notation 0,
  model-artefacts P0 0, cargo fmt --check 0, git diff --check 0.
- **Concurrent session**: merged `origin/main` `ed29d98bfa` (`8989f08cc2`, pushed to origin/lane
  by that session), committed merge-tail refresh (`d92f1e38ec`, `48822b2de1`) and **WP-12 #3162
  C-U7** (`38932b3617`: `.claude/skills/strategy-architect/SKILL.md`, `archimate-modeller` viewpoints,
  `crates/domain/tests/profile_viewpoints.rs`, `crates/actions/tests/skill_allowlists.rs` +
  `harness_role_skills.rs`, `arch_strategy_architect.sh` CU7.1–4, `CLAUDE.md` Roles row) — not yet
  audited by this session. Its modified files `docs/evidence/closure-open-items.json` and
  `scripts/ci/tests/design_pack.sh` left untouched.
- **Open question recorded**: pre-existing #3146 snapshot grounding nits (AP-19 B4→GO-11, AP-04
  B6/GO-12, AP-13 GO-11, AP-01 realization path wording) left unchanged — editing the pinned
  snapshot would break its hash and the live v5 row; candidate follow-up only.
- **NEXT (this lane)**: verify/audit WP-12 #3162 (harness `arch_strategy_architect.sh`
  CU7.1–4, `cargo fmt`, `check-skills.py --check`), then WP-13 #3163 C-U8.
- **Still deferred by owner hold**: push (any further commits), preflight compile/runtime for
  WP-11/WP-12 Rust tests, PR #3317/#3343 (other sessions), `served-spec.lock.json` refresh,
  walk-census freeze, GitHub writes, all live acts.

### Session 13 addendum (2026-12-22) — WP-12 verified; WP-13 #3163 C-U8 built and committed

- **WP-12 #3162 verified** at `5bcd8f98b6`/`79d86c3f64`: `arch_strategy_architect.sh` CU7.1–CU7.4 =
  0 each; `check-skills.py --check` 36 skills / 4 agents, 0 failures; `cargo fmt --all -- --check`
  = 0; `early-gate` = 0. Independent `validator-deep` = PASS-WITH-FINDINGS (CU7 harness non-vacuous
  via mutation; pinned `capability -[realization]-> course_of_action` matches `01-prior/03 §3.1` /
  `ALL-DOCUMENTS.md:108`; profile `realization` is `RelationshipRule::Any`, so legality is a doc
  pin). Code findings closed: `crates/domain/tests/profile_viewpoints.rs` now parses every edge
  segment, checks endpoint kinds against `ELEMENT_KINDS`, SameLayer legality for the four
  structural kinds, `Kinds` rules and malformed segments, plus the negative control
  `an_illegal_endpoint_is_caught`; `.claude/skills/archimate-modeller/SKILL.md`
  `business_capability_map` gains `business_service -[realization]-> capability` (source-stated,
  BUSINESS-ARCHITECTURE §6 / TRACEABILITY (j.2)). Concurrent commit `79d86c3f64` added
  machine-denied scopes and the pinned value-stream direction to the harness. Open for owner:
  the `CLAUDE.md` `strategy-architect` row was agent-edited in `38932b3617` though R-08 says
  owner-applied — confirm owner application; the allowlist includes destructive `models.delete`,
  `architecture.artifacts_delete|retire`, `capabilities.retire` within the required families —
  confirm intended. Still deferred: Rust compile/runtime (preflight pending push hold), GitHub
  claim/DoD (held).
- **WP-13 #3163 C-U8** — `65cc200e11` (feature) + `3a30023496` (validator-deep findings):
  - P1 `apps/web/src/screens/architecture.rs`: sixth tab `("motivation", "Motivation & Strategy")`
    (the five existing tabs unchanged); reads `models.list` (published only), `model_views.list`,
    `model_elements.list`, `trace_links.list` (from/to `model_element`, no cursor),
    `architecture.artifacts_list|_get`; renders the published view via `screens::models::Diagram`,
    elements grouped by kind, trace chips, bound artefacts + binding state; every read gated on
    `has_action` and the active tab.
  - P2 `apps/web/src/screens/v2.rs`: `BenefitTrace` reads `benefits.trace` (input
    `benefit_profile_id`); `load_benefits` / `ProgrammeBenefits` trace column
    (`programme-benefit-trace`) and the L2 rail (`l2-benefit-trace`) state `unlinked` literally,
    render derived `lead_counts.{captured,qualified,handed_over}`, show server refusals verbatim;
    no percentage/driver/goal authored. Empty status text aligned (`trace state unknown`).
  - P3 `apps/web/e2e/motivation-strategy.spec.ts` (504 lines): `@verify=CU8.1`–`CU8.4`;
    four-state titles `[happy]` / `[empty]` / `[error]` / `[refusal]`.
  - Validator-deep round 1 = PASS-WITH-FINDINGS (no blocking; action shapes verified against
    `crates/actions/src`; pre-existing unreachable `"decisions"` arm after `_ =>` confirmed
    pre-existing, not fixed). Fixed in `3a30023496`: silent 200-row truncation on `trace_links.list`
    now flagged (`ms-trace-truncated`, full-page detection), absent-action messages instead of
    false "no rows" (`ms-view-absent` / `ms-elements-absent` / `ms-traces-absent` /
    `ms-artifacts-absent`), element and trace reads split (a trace failure no longer blanks the
    element list), views heading "The model's view" (views are not revision-filtered), module doc
    six tabs.
  - Gates at `3a30023496`: `web_four_state.sh <spec>` = 0, `rustfmt --edition 2024 --check` both
    files = 0, `web_no_fixture.sh` = 0, `t18_l2_delivery.sh` = 0, `early-gate` = 0,
    `git diff --check` = 0. **Unproven until push/approval**: wasm compile + clippy
    (preflight/web.yml), Playwright execution (no build), GitHub claim/DoD writes. Pre-existing
    bug recorded: `architecture.rs` wildcard `_ =>` arm precedes `"decisions" =>`, so the
    Decisions tab is unreachable — follow-up only.
- **Concurrent session commits on the lane (not mine, present at HEAD)**: `f9760e0735` (lane gate
  blockers: SPEC_V2 digest pin, closure carrier re-point, design-pack part balance), `a966064cfb`
  (`served-spec.lock.json` refresh, 1253 ops), `99630c9956` (read-only live reads +
  worktree-relative lane docs), `79d86c3f64`, `fad4f12825` (walk exemptions). Its uncommitted
  `docs/evidence/rework/GEMBA-WALK-gate.json` was left untouched; the worktree-relative header
  wording in this file came from that session and is committed with this ledger entry.
- **NEXT (this lane)**: WP-14 — #3164 C-U6 bindings (+ #3111 BA1.3); harness
  `arch_programme_model_bindings.sh` CU6.1–9; next free migration `0243`.
- **NOT THIS LANE**: blog fixes #3248/#3250/#3273/#3274/#3275; #2441/#2417; #3184 PR #3317; #3343;
  other worktrees.
- **OPEN / BLOCKED (owner approval)**: push (commits local, no preflight), PR, walk-census freeze,
  GitHub claim/DoD/comment writes, all live acts (migrations, approvals, tenant-A authoring,
  Wave D runs); `CLAUDE.md` `strategy-architect` row owner confirmation (above). The concurrent
  session refreshed `served-spec.lock.json` locally (`a966064cfb`) — not yet verified by this lane.

### Session 13 addendum (concurrent session) — WP-12 build, gate blockers, live reads

Owner answers this session (2026-12-22): (Q1) build **WP-12 #3162 C-U7**; (Q2) **no push** — no
git push, PR or GitHub writes, signed local lane commits only; (Q3) **fix all** gate-affected
check-1b blockers on the lane; (Q4) **add read-only live checks** (no live writes); (Q5) **owner
directs adding** the `strategy-architect` row to repo `CLAUDE.md` § Roles in a local lane commit
(this answers the open-for-owner row above — the edit is owner-directed); (Q6) refresh
`served-spec.lock.json` via the sanctioned `cargo-guard.py` writer route.

- **WP-12 #3162 (this session)**: `38932b3617` initial — `.claude/skills/strategy-architect/SKILL.md`
  (52 machine-grantable actions across the 10 required families, no approve/decide), viewpoints
  pack, `crates/domain/tests/profile_viewpoints.rs`, allowlist tests in
  `crates/actions/tests/skill_allowlists.rs` (`cu6_strategy_architect_allowlist`,
  `cu6_forbidden_approval_rejected`), `harness_role_skills.rs`, harness
  `scripts/ci/tests/arch_strategy_architect.sh` CU7.1–CU7.4, `CLAUDE.md` § Roles row,
  harness-only page. `5bcd8f98b6` round-1 `validator-deep` FAIL findings closed (pinned
  `capability -[realization]-> course_of_action`, machine-floor parse, Viewpoints section
  scoping, 36-skill page). `79d86c3f64` round-2 low findings (machine-denied scopes, pinned
  value-stream direction; swept the concurrent session's staged endpoint-legality tests + the
  `business_service -[realization]-> capability` edge). `validator-deep` round 2 =
  PASS-WITH-FINDINGS (all five findings closed). The concurrent session additionally moved the
  strategy-architect viewpoint keys into `### Viewpoints — strategy-architect keys` so
  `check-modelling-skills.py --all` keeps `### Viewpoints` = the 18 seeded diagram keys (seed
  coverage 18/18; `--all` 0); added the 5 architecture skills to `ROLE_SKILLS`/`ROLE_PLAYBOOKS`
  (checked 36 skills / 4 agents, 0 failures).
- **Gate blockers fixed on the lane**:
  - `f9760e0735`: `SPEC_V2_SHA256` corrected to sha256 of the merged `docs/SPEC_V2.md`
    (`5853015e…55`; merge `8989f08cc2` had pinned `3ea32638…`, which matched no commit); closure
    carriers #3191/#3192 (closed 2026-12-21) re-pointed to open catch-all #3069 per #3042
    (precedent #3193); `design_pack.sh` part-balance literal updated (220 DATA commands after
    #3146 added `check-principles.sh`; the concurrent session later expanded DATA to the
    231-command list with the WP-11/WP-12 scenario commands).
  - `a966064cfb`: `served-spec.lock.json` refreshed via `cargo-guard.py build --locked -q -p
    conveyor-server --bin conveyor` + `scripts/ci/served-spec-lock.sh --write` (1253 ops,
    +14/−10; adds `architecture.assessments_remove`, `benefits.trace`, `campaign.get`,
    `campaign.list`); `--check` against the built binary = 0.
  - `fad4f12825`: `docs/evidence/walk-exemptions.json` gains exemptions for the lane's new
    served actions (`architecture.assessments_remove` plan #3154; `benefits.trace` web-only
    #3163; `campaign.get`/`campaign.list` server-side #3159; `model_elements.list` web-only
    #3163) — fixes `walk_grounding.sh` and `build-walk-coverage.py --print`/`walk_coverage.sh`.
  - `9d930dc9d1`: `docs/evidence/rework/GEMBA-WALK-gate.json` re-recorded (`check-gemba-walk-gate.py
    --run` exit 0, 55/55 named checks; local harness: fresh postgres:19 + redis containers +
    published image `latest@sha256:4f9f9ca…` on 8930, dev-seed + test-tenant, serve+worker; walk
    wasm package copied from the peer worktree for the world spec; browser lease held; harness
    containers stopped after). `--check` = 0.
  - `99630c9956`: read-only live evidence `docs/evidence/architecture-buildout/live-reads-2026-12-22/`;
    home-directory paths removed from the lane docs (fixes `check-docs.cjs`).
  - `build-docs.py` regenerated (2328 sources) → `check-docs.cjs` 0, `programme_progress_docs.sh
    all` 0. Verified at HEAD: `msp_plan_artefacts.sh` 0, `closure_reviews.sh` 0,
    `closure_item_owner.sh` 0, `t17_gate.sh` 0, `standing_gates.sh` 0, `design_pack.sh` 43/0,
    `walk_grounding.sh` 0, `walk_coverage.sh` 0; **`bash scripts/ci/design-pack.sh --data`
    (220-command list) exit 0 in 436 s**. (The concurrent session's 231-command DATA expansion
    needs its own data run; not yet run here.)
- **Read-only live checks** (tenant `nonagentic`, deployed pod `conveyor admin action invoke`,
  image `latest@sha256:4f9f9ca…`; no writes; evidence in `live-reads-2026-12-22/`):
  - WP-11 open question: the live approved, non-superseded v5 `principles_catalog` row
    `01a29265-dc42-7a32-9421-fda93f18518e` (PLATFORM project `01a1d039-0d39-79ce-84b6-1173b94bc67f`,
    v2, supersedes `01a26a20-…` v4) carries **no `meta.snapshot_sha256`** (meta keys: author,
    crosswalk, reissue, related_initiative, review_date, reviewer, status, version); its 33
    entries are exactly `AP-01…AP-33` and match `docs/architecture/principles/catalogue.v5.json`
    on statement/rationale/implications/short_name/enforcement/category/origin (0 mismatches).
    The lane's entry-content verification path accepts it.
  - Tranche 17 `authorised` v2 (`authorised_at 2026-12-21T20:42:25.957917Z`, review
    `01a29a57-6339-7860-bf80-284235ea0fd9`), tranche 16 `closed` v3; five ARCH projects `active`
    v3; WBS 11 milestones / 28 work packages, 0 unparented.
- **Unchanged**: no push (origin/lane still `48822b2de1`; local lane ahead); Rust compile/runtime
  for WP-11/WP-12/WP-13 Rust tests waits for preflight; GitHub claim/DoD writes held; all live
  acts pending.

### Session 14 addendum (2026-12-22) — pre-push pre-existing bug sweep (owner: fix all before push)

Owner direction: push approved only after ALL pre-existing bugs are fixed; fresh agents used to
find and fix them; `CLAUDE.md` strategy-architect row confirmed owner-applied; destructive
allowlist actions (`models.delete`, `architecture.artifacts_delete|retire`, `capabilities.retire`)
confirmed intended.

- **Fresh-agent bug sweep over the 34-file unpushed surface** (5 fresh agents; all findings fixed,
  no blocking left):
  - `be8675e7b0` web (`apps/web/src/screens/architecture.rs`): unreachable `"decisions"` tab (wildcard
    `_ =>` preceded it — moved after), `entries`/`links` now refresh after lifecycle actions,
    project `<select>` shows persisted selection, profile/projects read errors no longer show
    perpetual "Reading…", cross-model trace chip orientation (WP-13 follow-up).
  - `739d284976` Rust store/tests: `principles_catalog` type-key bypass in approve + missing-board
    detector; snapshot/advance parity (superseded set project-scoped, deterministic artefact
    selection, waiver `status='expired'`, phase-code validation, materialise node matching +
    no duplicate phase); `artifact_requirements` malformed root refusal; conflicting
    `phase_advance_approval` project ids rejected; `stakeholders: false` blank; refusal text;
    vacuous assertion; parity fixtures.
  - `84beac0b58` harness/skills: `profile_viewpoints.rs` parser escaping/table delimiter, modelling
    skill viewpoint ownership split (kept 240-line cap), `ROLE_SKILLS`/`ROLE_PLAYBOOKS` five missing
    harness skills, PU3.3 negative fixtures hit the intended call/422 site, design-pack DATA now
    lists the 11 PU3.x/CU7.x scenario commands (231 commands, parts 77/77/77).
  - `6c99d5a185` docs/pins: `architecture.js` + `.mmd`/SVG + DATA-DOC.3 to measured counts,
    `current-state.md`/`future-state.md` programme/seed counts to coverage.json (81 total / 75
    seed), `campaign.*`/`lead.*`/`sales.*` family claims corrected in current-state + capability
    model, `C2REG.5` pins strengthened, AP-21…AP-33 enumeration completed in
    data-architecture.md, `data-maturity-roadmap.md` + `programme-architecture.md` counts.
  - `f0a380c202` remaining docs/proof: `service-catalogue.md`, AS-31/AS-33, `resource-gap-analysis.md`,
    `plateau-plan.md`, `state-by-tranche.md`, `proof/{audit/corpus,classification,contracts/contracts}.json`,
    `c2_registration.sh`; `docs/design/data/issues.json` refreshed after the live relabel.
  - `c2bab82e80` merqi labels: `docs/plans/merqi/M0/session-playbook.md` now labels merqi units with
    `M#` (never `T14`/`T15`/`T16`); `scripts/ci/ready_repair.py` derives merqi tranche from `M#`, warns
    on stale tranche labels, self-test pins.
  - **Live GitHub write (approved)**: issue #3286 relabelled `T15` → `M5A` (merqi M5A content unit
    mislabelled with the V2 slice T15 project key); `docs/design/data/issues.json` refreshed
    (1753 issues), `build-coverage.py`, manifest re-pinned (`check-data.cjs` 2269/0), ENV-QUEUE-2
    now passes (29/0).
- **Peer WP-14 commits landing on the lane during the sweep (not this session's)**: `77d96f9e7f`
  (migration 0271 + BA1.3 artifact types + 239 count updates), `887daf5e70` (BA1.3 docs/standard
  checks), `9cb1edbaaa` (archimate-modeller owns the three new BA1.3 diagram keys). `PU3.5`,
  `DATA-DOC.1/3`, `check-data-architecture` (239 migrations) green at HEAD. Peer WIP (untracked
  `0244`, WP-14 Rust, `arch_model_bindings.rs`, `model_binding.rs`, etc.) stays uncommitted.
- **Gates green at HEAD `9cb1edbaaa`** (working tree with peer WIP excluded from counts): early-gate,
  push-check, cargo fmt --check, c2_registration, capability_envelope 29/0, data_architecture_review
  10/0, design_pack 45/0 + self-test, check-skills 36/0, check-modelling-skills --all (21 keys),
  check-data-architecture, check-migration-ledger, check-registry-invariants, conformance corpus +
  bridge + tests, build-coverage --check, check-coverage, check-data 2269, check-claims-feed,
  issue_registry_fresh, ready_repair + self-test, merqi_m0_registration, m0 gate self-test,
  AROUTE.4, build-docs --check, CU7.1–4, PU3.1–7, CU0.1–5, ADMP1.1–3.2.
- **Known residual**: `docs/plans/architecture/data-maturity-roadmap.md` still says 238 migration
  files (peer owns the next commit); peer WIP `migrations/0244` makes working-tree migration count
  240 (HEAD is 239) — count harnesses verified at HEAD state before 0244 appeared; Rust
  compile/clippy/Playwright still wait for preflight/CI after the push.
- **Push**: owner approved after the pre-existing fixes; push of `lane/architecture-buildout` to
  `origin` to be performed at the end of this session (preflight is the compile loop).
- **Owner direction 2026-12-22 (after the push)**: the preflight run `51017214942` for
  `f37d8c4592` was **cancelled** on the owner's instruction. Multiple sessions share this one
  local worktree: **no session pushes any more**; every session finishes its remaining work as
  signed local commits on `lane/architecture-buildout` in this worktree, and when ALL the work is
  finished **one PR for the whole lane** is opened — only after the owner approves it. The lane
  already on `origin` ends at `f37d8c4592` (pushed before this direction); local commits beyond it
  stay local until the PR is approved. Peer `wp-14-architecture-buildout` informed (same rule).

### Session 15 (2026-12-22) — WP-14 #3164 C-U6 + #3111 BA1.3 and follow-ups (#3338/#3339/#3340/#3344/#3067), local only

Owner direction this session: build the follow-ups and WP-14 completely locally first; stay
local-only (no push/PR/GitHub writes); WP-14 scope = C-U6 + #3111 BA1.3; no live work at all.

- **BA1.3 — #3111 (commits `77d96f9e7f`, `887daf5e70`, `9cb1edbaaa`)**:
  - migration `0282_phase_b_business_artifact_types.sql` creates non-mandatory Phase B `artifact_type`
    rows `business_footprint`, `functional_decomposition`, `value_stream_stages` (positions 38–40;
    `seed_standard_tx` 38→41 rows, T9 acceptance record → 41 rows, migrate ledger 243).
  - `docs/architecture/conveyor-strategy/manifest.json` binds all 5 Business-layer views (4 new
    bindings; `model-artefacts.py` now allows distinct views of one artifact type); BUSINESS-
    ARCHITECTURE §13/§14 + README record the local landing; taxonomy/standard checks 38→41.
  - `business_layer_extension.sh BA1.3` added (migration, 41-row standard/record, 5 bindings,
    model-artefacts check, negative fixtures); `archimate-modeller` `### Viewpoints` owns the three
    new seeded diagram keys (check-modelling-skills --all 21 keys).
  - Migration count 238→239→240 (0244 below) refreshed in current-state, data-architecture-review,
    data-maturity-roadmap, plateau-plan, architecture.js, diagrams and DATA-DOC pins.
- **WP-14 #3164 C-U6 (`7cc0662954`)**:
  - `models.traceability` returns `bindings` (`BindingCompletenessOut`): 21 active capability rows
    and 3 value streams (programme-portfolio scoped; `default` placeholder excluded) each exactly
    one active `traces` link; campaigns `realises`→`course_of_action`; outcomes `realises`→
    `benefit_profile`; strategy sets `derives`→`goal`; `unbound[]` names missing rows without
    invention; duplicate canonical `meta.key` and duplicate active traces fail named; element
    counts 21/3/14/7/33. Read-only store module `crates/store/src/model_binding.rs`; programme
    anchor read from `model.programme_id` (C-U4 column) with legacy `meta.programme_id` fallback
    and existence check.
  - Committed mirror `docs/architecture/programme/manifest.json` (`content_hash: null`,
    live-pending) + `scripts/check-programme-model-mirror.py` (named mismatch failure). Live
    `models.validate`/`models.publish`/content_hash remain live-pending (owner: no live work).
  - `crates/actions/tests/arch_model_bindings.rs` CU6.1–CU6.9 (authoring+mirror; mismatch;
    counted bindings; exactly-one links; unbound without invention; element counts/unique keys;
    duplicate traces; model-backed Phase A/B advance; `benefits.trace` over B1–B12 from
    `seed/programme-definition.json`); harness `arch_programme_model_bindings.sh` CU6.1–9 static
    + mirror checks.
  - `validator-deep` audit (read-only) verdict FAIL with 3 blocking findings: (1) anchor read only
    meta → fixed (column anchor + existence), (2) tenant-wide default value streams → fixed
    (portfolio scoping + placeholder exclusion), (3) `served-spec.lock.json` stale for the changed
    `models.traceability` output schema → **pending** a served-spec writer from a binary built
    with this change (cargo-guard build running at session end; see OPEN/BLOCKED).
- **Follow-ups**:
  - `99a4208687` #3338 PGST: snapshot `phase_progress` applies the bound-model freshness rule
    (`model_publications` published content_hash; `stale_bound_artifact_refusal` →
    `architecture_artifact_model_stale`); PGST.1–2 tests in `snapshot_measure.rs` and
    `arch_model_artefacts.rs`; `arch_phase_model_stale.sh` PGST.1–2.
  - `89b9103207` #3339 WFK: migration `0283_waiver_review_calendar_tenant_fk.sql` adds
    `architecture_waiver_tenant_id_key UNIQUE (tenant_id, id)` and replaces the single-column
    waiver FK with a tenant-composite FK; ledger 244; data catalogue regenerated; 240 counts;
    `arch_waiver_calendar_fk.sh` WFK.1–2.
  - `499e6323ee` #3340 CADR: `campaign.create` checks project-in-programme, strategy-set programme/
    portfolio anchor against programme portfolio, and course-of-action model programme/portfolio
    anchor before any write; 422 `anchor_mismatch`; CADR.1–4 tests + harness.
  - `f51039dd21` #3344 STUD: `build-coverage.py --check` parses the `coverage.js` wrapper
    (`parse_committed_document`/`stale_project_lines`, no `committed=None`); issue-registry
    workflow triggers on `edited`; diagram `.source.sha256` sidecars written by the renderer,
    `check-architecture-diagram-renders.py` fails named on stale `.mmd`; DATA-DIA.1 runs it;
    data diagrams re-rendered; STUD.1–3 harness.
  - `ba708c3407` #3067 CLOWN: `closure_t9_board_contracts.sh` CLOWN.T9.1–4 verifies the four P1
    findings' code guards/tests (stub board ART.6, typed/projected artefacts + same-project links
    ART.9, adoption board decision ART.10, cross-project supersede ART.11) and the open T9 carrier
    issue 3067; findings were already delivered by WP-1/WP-6; no new product code.
- **Verified at HEAD (local)**: `early-gate.sh` 0; `check-migration-ledger --check` (240) 0;
  `check-data-architecture --root . --check` 0; `check-registry-invariants --check` 0;
  `check-principles.py --root .` 0; `check-skills --check` (36/4) 0; `check-modelling-skills
  --all` (21 keys) 0; `check-p0-notation.sh` 0; `model-artefacts.py --check --project
  CONVEYOR-STRATEGY` 0; `build-coverage.py --check` 0; `arch3100_architecture_package.sh` 0;
  `business_layer_extension.sh` BA1.1/1.2/1.3 0; `arch_programme_model_core.sh` CU9.1–3 0;
  `arch_principles_derivation.sh` PU3.5 0; `data_architecture_review.sh` 10/0 (incl. DATA-DIA.1
  with render digest check); `closure_item_owner.sh` + `closure_reviews.sh` 0; new harness
  scenarios CU6.1–9, PGST.1–2, WFK.1–2, CADR.1–4, STUD.1–3, CLOWN.T9.1–4 all 0; rustfmt
  --check on all edited Rust files 0; `git diff --check` 0.
- **OPEN / BLOCKED (owner/no-live rules)**: served-spec.lock.json refresh needs a binary built
  with the changed `models.traceability` output schema (cargo-guard writer build in progress;
  commit/pending if it completes); Rust compile/clippy/tests (including the new Postgres-backed
  `arch_model_bindings.rs`, `snapshot_measure.rs`, `campaign_join.rs` cases) have no compiler
  verdict until the next preflight after owner-approved PR/push; migrations 0243/0244 not executed;
  no live model validate/publish/content_hash, no approvals/owners, no GitHub writes; peer
  session's untracked `docs/plans/merqi/M8/tenant-a/` left untouched.

### Session 16 (2026-12-22) — marketing M-A/M-B/M-C WPs (merqi) with agents + validator-deep

Owner direction restated: use agents with their skills to continue the build-out over multiple
sessions in this one shared worktree; **no push, no PR, no GitHub/live writes until the owner
approves**. Our scope was disjoint from peer `wp-14-architecture-buildout` (WP-14 #3164, #3338,
#3339, #3340, #3344, #3067) and session 16 `togaf-archimate-capability-gaps`.

- **Committed locally (signed)**:
  - `fc674cae31` — **#3337 M-A**: `docs/plans/merqi/M8/tenant-a/` versioned conveyor (tenant A)
    strategy + brand content package: positioning, ICP, 8 personas, 28 claims each citing an
    existing published repository doc + exact section + evidence quote, messaging hierarchy +
    7 placements, brand identity (name, voice, visuals, narrative, PVI candidate identity)
    grounded in recorded brand facts; `evidence.md/json` marks live tenant-A authoring and
    person approval of every claim/identity live-pending (no approval row, no agent
    self-approval). Harness `scripts/ci/tests/merqi_tenant_a_content.sh` MA.1/MA.2 (14 negative
    fixtures). Audit round 1 FAIL → fixed output contract to `ok: MA.x` (scenario_attest harvests
    both = true), normalised frontmatter status, manifest hashes, MA.2 table-row checks.
  - `e15f0a26f8` — **#3341**: `documents_request_publish` calls
    `crate::strategy::require_publishable_tx` after load and before
    `require_precondition_with`/`request_publish_tx`/event → 409 `claim_unapproved` /
    `brand_identity_unapproved` with no request/event; non-strategy docs unaffected; two tests
    in `strategy_capability.rs` + offline harness `merqi_request_publish_gate.sh` RPUB.1/2
    (runtime pending preflight). validator-deep: PASS, no findings.
  - `93ac2cc733` — **#3336**: shared CI-evidence pin path in `scripts/verify-project.py`
    (reuses `gate_evidence.py`, default `docs/evidence/rework/<KEY>/ci-evidence.json`, CLI
    `--ci-evidence-pin`, contained paths, recorded output bound to `output_digest`, missing
    file always fails, all pin lines recorded); 8 manifests wired to consult the pin path
    without fabricating pins (honestly red until real CI evidence); harness
    `merqi_ci_evidence_pin.sh` PIN.1/2 (12 negative fixtures). Audit PASS-WITH-FINDINGS
    (2 medium, 2 low) → all fixed.
  - `d67a730281` — **#3346**: 15 merqi verify docs authored from existing evidence (M4.1/4.2/4.4,
    M5A.3–.5, M5B, M5C, M5T.7) with live clauses live-pending; M5T.5 retargeted to
    `service_endpoint_engine` (brief's tenant-URL/sealed-token assertions) keeping pin wiring;
    `docs/evidence/rework/M5V.json` regenerated honestly at snapshot `6f9428ac72…` (10 checks
    + gate, 0 pass/10 fail, no pin); harness `merqi_verify_docs.sh` MVDOC.1–4. Audit
    PASS-WITH-FINDINGS → findings 2–5 fixed (engine target, doc count, snapshot dynamic check,
    intended-reason fixtures); finding 1 **held** (issue #3346 MVDOC.4 Verify line needs owner
    approval to point at the harness).
  - `5902f39974` — **#3345**: `docs/plans/merqi/wave-d/` local definitions D1
    (site.plan/publish/verify + documents.create D1.4), D3 (`produce.deck`; truthful note
    no produce.*/decks.* approval_target → approval_policies.get not_applicable, real invoke
    controls, produce.qc omitted as incompatible), D5 (`analyse.site` over D1.4 stored active
    document closing publish→proof), D6 (action_invocation rows visible via audit.list reading
    co-written audit_event; replay/failure transaction wording accurate); live clauses
    live-pending on #3164/#3337/owner approval; D2 out of scope; D4 shipped #2916. Harness
    `merqi_wave_d_campaigns.sh` WVD.1–4. Two audit rounds: round 1 FAIL (false approval-policy
    claim, unreachable D5 document) → fixed; round 2 PASS-WITH-FINDINGS (produce.qc incompatible
    with DeckRenderOut + 3 low) → fixed.
- **Verified at HEAD (each harness exit 0, scenario_attest harvest true, early-gate 0)**:
  MA.1–2, RPUB.1–2, PIN.1–2 (+ verify-project --self-test, test_gate_evidence 9 OK), MVDOC.1–4,
  WVD.1–4, `rustfmt --edition 2024 --check` on the two Rust files, `git diff --check`.
- **Peer commits verified read-only** (`validator-deep` over 5d169dfc12..953d46cbfd):
  PASS-WITH-FINDINGS — all CU6.1–9, PGST.1–2, WFK.1–2, CADR.1–4, STUD.1–3, CLOWN.T9.1–4 = 0 and
  repo gates green; findings relayed to peer (CU6.1 live-pending manifest hash not accepted;
  89b9103207 non-bisectable; 0244 comment; snapshot.rs spacing — the latter two picked up by
  session 16 `togaf-archimate-capability-gaps`).
- **OPEN / BLOCKED (owner/no-live rules)**: no push/GitHub writes; held issue #3346 MVDOC.4
  Verify-line change; preflight pending for Rust compile/tests (WP-14 bindings, #3341 tests,
  snapshot tests); `served-spec.lock.json` stale for WP-14 `models.traceability bindings`
  (needs built binary/CI); migrations 0243/0244 not executed; all live acts (tenant-A authoring,
  person approvals, Wave D runs, M5V/merqi CI evidence pins) remain live-pending; no live rows
  claimed. Pre-existing red noted: `check-blog-programme-gate.py --self-test` stale
  `blog_seam_variable.rs` pin (from 3f0a1ae6c6, unrelated to our WPs).
- **Peers**: `wp-14-architecture-buildout` completed its commits; session 16
  `togaf-archimate-capability-gaps` is now on the lane (will merge origin/main; owns
  seed/**, .claude/skills/**, docs/plans/architecture/**, snapshot.rs, bindings harness).
  Our merqi files are off limits to them.

### Session 17 (2026-12-22) — lane merge with origin/main, TOGAF/ArchiMate inventory, architecture role split (line-management vs change-management)

Owner direction this session: check remaining TOGAF/ArchiMate features; if not a lot, split the
architecture roles (strategic, enterprise with future domain/system, programme, solution) and
build the line-management architecture capability (strategic + tactical) and the change-management
architecture capability (programmes/projects, MSP/SAFe just-in-time architecture and the runway),
each with its own processes/procedures/artifact standards. No live work; no push; lock files left
for PR time; merge origin/main into the worktree.

- **`e1ed6d6532` validator-deep lows** (peer's audit of 5d169dfc12..953d46cbfd): `snapshot.rs`
  stale-model detail spacing fixed (format continuation, single space); CU6.1 harness asserts the
  committed manifest is `live-pending` (status/content_hash/published_revision_id/live fields) and
  prints `LIVE-PENDING` — CU6.1 is not accepted until the live publish runs. The non-bisectable
  `89b9103207` and the stale `0244` comment stay recorded only (forward-only file / history).
- **`1d904f54fc` merge origin/main `ebc76a481f` into the lane** (shared history, merge not
  rebase), 6 conflicts resolved: `proof/programme.rs` (union comments + `SPEC_V2_SHA256` =
  `92475aac21ea8b9d19dc68e55bc640e08f1379eaea3ea94c602d4577b31b70ea`), `architecture_support/mod.rs`
  (PF-1 v5 const + main's `use super::support`), `current-state.md` (lane's 308 tables / 1204
  actions), `probe-results.json` (merged witness_test sha `180384a9…`), `early-gate.sh` (both
  fixtures), `issues.json` (main's 08:50Z registry); `scripts/ci/tests/install_hooks.sh` interp.1
  now excludes `docs/design/data/issues.json` (the generated registry quotes #3318's scenario
  string, which turned main's own fixture red after the registry refresh — docs/skills/scripts
  still searched). `served-spec.lock.json` left for PR time (owner). Gitignored `coverage.json/js`
  regenerated locally (`build-coverage.py --check` 0).
- **`92aded26f0` TOGAF/ArchiMate gap inventory** `docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md`:
  measured at HEAD — ArchiMate 32/61 kinds (29 deferred by the 2026-12-19 decision; relationship
  matrix permissive by decision), TOGAF ADM + governance surface built (41 artifact_type rows, 45
  `architecture.*` actions, 1204 actions / 308 tables / 240 migrations, 14 procedure drafts), 24
  ADM GAP rows recorded; the only absent-buildable block is the architecture role/capability split.
- **`e7dcfc43d1` architecture role split + line/change-management capabilities**:
  - seed: active internal_agent roles `strategic_architect` (53 allowed actions, the
    strategy-architect allowlist + surfaces.show) and `enterprise_architect` (70 allowed actions,
    enterprise-governance set; no approve/decide); draft `domain_architect` beside
    `system_architect`; `programme_architect` stays standby and `solution_architect` active;
    role-dispositions 18 bound / 5 governance-only / 13 standby (36 roles); role texts + evidence
    rows added (agent_id null, live-pending); `organisation.rs` seed counts 48/18; skills
    `strategic-architect` and `enterprise-architect`; CLAUDE.md § Roles rows + harness-role-skills
    rows; PREAG OWNERS adds enterprise_architect for its 13 Preliminary actions.
  - docs: `docs/plans/architecture/architecture-roles-and-capabilities.md`;
    `docs/plans/procedures/line-management-architecture-procedures.md` (PR-LMA-01..03 + re-seated
    PR-ARCH-01/02/03/04/06/07/08/14, **LMA-AS-1**);
    `docs/plans/procedures/change-management-architecture-procedures.md` (PR-CMA-01..03 JIT
    architecture, runway enabler intake, programme contract set-up + re-seated
    PR-ARCH-05/09/10/11/12/13, **CMA-AS-1**). Drafts only: no procedure published live, no
    approval/owner/live row.
  - harness: `scripts/ci/tests/architecture_roles_split.sh` ARCHROLE.1..4, LMA.1..3, CMA.1..3 all
    exit 0 (negative fixtures included); verify_id_audit classifies the 10 ids exit-code-witness.
- **Verified at HEAD (each exit 0)**: `early-gate.sh`; `verify_id_audit.py`; `check-skills.py
  --check` (38 skills, 4 agents); `check-modelling-skills.py --all`; `check-agent-wiring.py` +
  `--self-test`; `agent_wiring.sh`; `agent_wiring_check.sh`; `preliminary_agent_roles.sh`
  PREAG.1/2; all 10 `architecture_roles_split.sh` scenarios; `toolkit_bindings.sh`
  TOOLBINDP1.1/1.2/2.1/2.2; `check-principles.py`; `check-p0-notation.py`; `check-migration-ledger`
  (240); `check-data-architecture` (308 tables/3811 cols); `check-registry-invariants` (1204);
  `model-artefacts --check CONVEYOR-STRATEGY`; `build-coverage.py --check`;
  `arch_maturity_skills.sh` MAT.1/SKL.1; `maturity_skills_hardening.sh` MSH.1/2;
  `arch_capability_catalogue.sh` CU1.8; `arch_capability_reconcile.sh` CU0.1;
  `arch_strategy_architect.sh` CU7.1; `arch_programme_model_bindings.sh` CU6.1/6.2;
  `arch_phase_model_stale.sh` PGST.1/2; `programme_progress_docs.sh PROGDOC.7`; `build-docs.py
  --check` (2354 sources, 0 failures) + `check-docs.cjs` (13 checks) after regenerating the
  gitignored docs pack locally (tracked tree unchanged); `cargo fmt --all -- --check`;
  `git diff --check`.
- **validator-deep over `e6de564253..HEAD`**: PASS-WITH-FINDINGS — all gates exit 0; findings fixed in
  the follow-up commit: `early-gate.sh --self-test` stub missing `gate_remediation_wiring` (main-side
  red), inventory 18 mandatory/23 optional, 13/14 procedures name R-H04, 19 `trace_link` ends
  (`END_TYPES`), LMA-AS-1 `phase-a`, PR-LMA-03 outputs, role-text escalation targets -> programme
  manager, inventory post-split update; accepted low: ARCHROLE.4 negative fixtures exercise the
  same helper predicates the positive branches call (not a forged full tree).
- **OPEN / BLOCKED (owner/no-live rules)**: no push/preflight — Rust compile for `snapshot.rs`,
  `organisation.rs` counts and the role seeds waits for the owner-approved PR; no live re-seed,
  procedure publication, artefact approval or agent creation (role-text evidence agent_id null);
  `served-spec.lock.json` stale, left for PR time; design-pack `--data` not run.

### Session 17b (2026-12-22) — `conveyor-strategy-buildout`: remaining arch + marketing WPs (decision packs, DU4, Wave D/E, served-spec)

Owner direction this session: decision packs first, then parallel disjoint streams; lift ruling 26
all the way for local authoring; prepare #3165 DU4 locally now; refresh served-spec.lock.json via
the sanctioned interactive cargo-guard route. Local-only: no push, no PR, no GitHub/live writes.

- **Phase 0 decision packs (`c9644fa0e5`)**: #3186 PT-1 `docs/evidence/architecture-buildout/pt1-benefit-baselines/`
  (BL-01…BL-05 all measured `unavailable` with read-only probes/reasons, owner disposition pending,
  `benefit_baselines_pt1.sh` PT1BASE.1–2); #3342 C1 `docs/evidence/architecture-buildout/c1-baseline-model/`
  (measured contradiction, Options A/B with unapplied diffs, recommendation Option B — owner choice
  still pending; harness not yet authored). validator-deep PASS-WITH-FINDINGS → fixed (store-guard
  wording, owner-recorded disposition branch, C1 hunk/citation fixes).
- **#3185 PT-2 (`d67432e228`)**: read-only live re-measure 2026-12-22 (153 live contracts, 175
  reviews, 53 covered / 100 uncovered across 54 projects; 127 projects / 54 with / 73 without live
  contract; 0 waivers, 0 self-reviews); prepared P2 review/waiver/disposition and P3 contract-gap
  plans (73 rows; 16 request+approve / 57 explicit reason; 17 active null-`adm_phase` are a
  measurement gap, not "no contract required"); `phase_g_compliance_coverage.sh` PT2GOV.1–3.
  validator-deep PASS-WITH-FINDINGS → fixed (contracts_supersede takes only id, null-phase rule +
  BL-P3-4 + fixture, pure Q15/Q15b/Q15c SQL, deployment protocol block).
- **#3182 PF-1 v5 page successor (`325520369e`, `ba5ed958a7`)**: `docs/architecture/principles/successor-page.v5.md|json`
  (33 AP entries, v4 body untouched), prepared receipt `principles-v5-page-successor.prepared.json`,
  `principles_page_successor.sh` PF5PAGE.1–3 (`ok:` lines for scenario_attest, dynamic
  verify-claims summary + ledger cross-check); publish/verify-claims --live live-pending.
- **#3183 D100 register (`29dabe80c2`)**: prepared `spec-d100` row (content hash `880035c3…`),
  109-row seed check, measured pack 118 adr rows without spec-d100, prepared `decisions.*` apply
  (idempotent) live-pending; `d100_live_register.sh` D100REG.1–2.
- **DU4 #3165 (`6dc8252d1a`, `1a4583b643`)**: `migrations/0284_drop_business_capability.sql` (clean
  DROP, 241 migrations), `migrate.rs` ledger 245, catalogue regenerated 308→307 tables / 3811→3799
  cols / 294 force-RLS / 215 mutable / 650 FK on 268 entities / 1526 glossary terms; DU4.2 re-point
  verified (no code/test requires the table; seed already re-pointed); rollback plan
  `backward_compatible=false` + `restore_path`; `arch_drop_business_capability.sh` DU4.1–3;
  `architecture.js` captions + diagram sources/SVGs re-rendered; WFK.2 245/241; DBT.2 updated for
  the 0245 canonical drop + negative fixtures; remainder doc next free 0246; validator-deep NO →
  all blocking/medium findings fixed; PU3.5 + data_architecture_review 10/10 green after peer merge.
- **Marketing lifted (ruling 26), Wave D/E (`9836b0ba5e`, `22af29bc6f`, `aaadd7201b`)**: M3 four
  verify docs, M6 two docs, M7 three docs (+ acceptance descriptions cleaned); Wave E local
  definitions `docs/plans/merqi/wave-e/` (WVE.1–8) and `merqi_wave_e_definitions.sh`; Wave D D2
  `d2-article.md` + `merqi_wave_d2_article.sh` WVD2.1–2 with the four closed blog blockers recorded;
  five merqi harnesses wired into acceptance/programme TOMLs (unique check ids incl.
  M5A-MVDOC2/M5B-MVDOC2/M5C-MVDOC2) and `scripts/ci/design-pack.sh` DATA (258 commands, 86/86/86);
  new arch harnesses also in DATA (PT2GOV.1–3, PF5PAGE.1–3, D100REG.1–2, PT1BASE.1–2, WVE all).
  C2+C3 audit PASS-WITH-FINDINGS (ruling 20/23 attribution, sales-pipeline seed facts, media paths,
  meta.measured_status, locales site.verify wording, paid-gate citation, lead.intake) → fixed.
  C1 audit PASS-WITH-FINDINGS (duplicate MVDOC.2, M5C check, ok: lines, D2 lift consistency) → fixed.
- **Peer merge (`30e6332b83`)**: origin/main 0dac9c8864 merged by session 18 (1205 actions / 206
  families; current-state 1205/206, 307 tables/241 migrations); PU3.5 + data_architecture_review
  10/10 green at `1a4583b643`.
- **OPEN / BLOCKED**: Stream D served-spec.lock.json refresh via cargo-guard build queued behind
  other sessions' slot holders (post-merge refresh still needed: lock/walk census/GEMBA gate still
  at the 1204-action census); no push/PR/GitHub writes; #3342 owner choice A/B pending; #3186
  owner disposition pending; all live acts (migrations 0243–0245, publishes, approvals, tenant-A
  authoring, Wave D runs, pins) live-pending; Rust compile/tests pending preflight.

### Session 18 (2026-12-22) — ArchiMate 3.2 profile completion (61 kinds + registry matrix), architecture role runtime activation, ADM Phase D artefact types, origin/main merge

Owner decisions (AskUserQuestion, 2026-12-22): work items = ADM Phase D artefact gaps + ArchiMate
3.2 profile completion + role-capability runtime completion; ArchiMate scope = **kinds +
relationship matrix**; role depth = **programme + domain + system**; live access = **no live
work**; no GitHub publish this session. Peer session `architecture-marketing-buildout` shared the
worktree; explicit-path staging only; no push.

- **`2a08eeb4a0` role runtime activation**: `programme_architect`, `domain_architect`,
  `system_architect` become active `internal_agent` jobs with least-privilege grants/allowlists
  (initially 61/66/56 actions; programme_architect's destructive `trace_links.delete` removed by the audit fix → 60/66/56, `surfaces.show`, must-not clauses, escalation routes; no approve/decide);
  dispositions 21 bound / 5 governance-only / 12 standby (38 roles); skills `domain-architect` +
  `system-architect` new, `programme-architect` updated to the change-management seat; CLAUDE.md
  § Roles rows; harness-role-skills rows; role-text evidence entries (agent_id null,
  live-pending); pins: `check-agent-wiring.py` RECORDED_COUNTS 21/5/12,
  `architecture_roles_split.sh` ARCHROLE.1 (5 roles, census), `preliminary_agent_roles.sh`
  OWNERS/ESCALATION_ROUTES/programme_architect bound, `organisation.rs` releases 21.
- **`ab178a29ed` ArchiMate profile completion**: all 61 registry concepts in `ELEMENT_KINDS`
  (Layer::Physical added), all 11 relationships `RelationshipRule::Matrix`, `MATRIX_TARGETS` +
  `RELATIONSHIP_MATRIX` (671 rows, 11,443 triples) + `relationship_allowed`, `ruleset_version` 2;
  validator consults the matrix; XMI maps all 61; svg Physical colour; offline checkers mirror
  the matrix (`check_model.py`, `check_business_model.py`, `check_strategy_artefacts.py`,
  `check_adm_phases.py`, `model-artefacts.py`, `check-modelling-skills.py`); 42 legacy projects,
  47 model files (244 matrix-illegal edges after the CONVEYOR-PLATEAU fix; 267/48 before)
  grandfathered by exact file path in `LEGACY_PERMISSIVE_MODELS` and not rewritten; CONVEYOR-PLATEAU draft model 23
  `plateau -[aggregation]-> work_package|deliverable` edges → `association`; validate.rs tests
  rewritten (plateau aggregates architecture elements/sub-plateaus; plateau aggregation of an
  implementation element is illegal; matrix-legal cross-layer example; out-of-profile fixture
  `widget`); package docs (GLOSSARY, ARCHITECTURE-VISION, TRACEABILITY, ADM-PHASES, STRATEGY-
  ARTEFACTS, README, ADM-PHASE-ARTEFACTS, checkers) + `build_package.py`; new harness
  `scripts/ci/tests/archimate_profile_full.sh` ARCHPROF.1–4; PLAT/ADMC/CU9 pins updated.
- **`30e6332b83` merge origin/main `0dac9c8864`** (first attempt aborted when the peer asked to
  wait; merged after peer commit): registry mirrors regenerated by
  `check-registry-invariants.py --write` → **1205 actions (1100 internal / 105 external)**;
  install_hooks union; test_verify_claims re-measured (623 writes / 46 destructive / 29 spend /
  1 send; 566 bindings / 131 residuals); PROGRAMME-PROGRESS regenerated (3593-row claims ledger);
  current-state lane side + 1205 actions / 206 families, 307 tables / 241 migrations;
  proof classification + probe digests refreshed (`bridge-report.py --write`, actions registry
  digest); served-spec.lock.json, walk-census.json, apps/walk/data/world.json, GEMBA-WALK-gate
  kept lane side — Stream D / walk re-record still pending after the merge.
- **`916ead0796` ADM Phase D artefact types (ADM-D-GAP-01/02 closed)**: migration
  `0285_phase_d_technology_artifact_types.sql` (6 rows, positions 41–46, NO FORCE RLS backfill
  pattern) + `seed_standard_tx` 41→47 with `technology_portfolio` (catalog), `application_
  technology_matrix`, `system_technology_matrix`, `platform_decomposition`, `processing`,
  `environments_locations` (diagrams; TOGAF's Environments and Locations is one diagram — the
  "four diagrams" wording corrected), non-mandatory d/hld (seeded standard carries only psa/hld);
  `migrate.rs` entry 246; pins: ADMC.1 (6 rows + 47), META.1, BA1.3, check_adm_phases 47,
  WFK.2 max 246 + 242 migrations, DBT.2 remainder doc highest 0246 / next free 0247,
  data_architecture_review.sh 242; taxonomy doc + ADM-PHASES/JSON gap resolutions + Phase D row
  + roles doc + inventory; current-state/data-architecture-review/architecture.js captions and
  data-full-scope + data-master-metadata diagrams updated 241→242 (delivery context 50→49) and
  re-rendered (sidecars refreshed); archimate-modeller Phase D viewpoints/edges (matrix-legal);
  package rebuilt.
- **Verified at HEAD (all exit 0 unless noted)**: `early-gate.sh`; check-skills (40 skills/4
  agents); check-modelling-skills --all (24 diagram keys); check-agent-wiring + --self-test;
  agent_wiring.sh; agent_wiring_check.sh; PREAG.1–2; architecture_roles_split ARCHROLE.1–4,
  LMA.1–3, CMA.1–3; ARCHPROF.1–4; ADMC.1–3; META.1–2; BA1.1–1.3; WFK.1–2; DBT.2; STUD.1–3;
  DATA-REV.1–2/DATA-ROAD.1–2/DATA-DOC.1–3/DATA-DIA.1 (10/10); PLAT.1–2; CU9.1–3; PU3.5; CU1.8;
  CU0.1; CU4.1; CU5.1; CU6.2; CU7.1; PGST.1; CADR.1; CLOWN.T9.1; arch3100 ARCH3100.1–2;
  architecture_sources.sh (522 citations); model-artefacts --self-test + --check CONVEYOR-STRATEGY
  / CONVEYOR-PLATEAU; package checkers (check_package, check_model, check_adm_phases,
  check_strategy_artefacts, check_business_model, check_kpi_heatmap_view); rustfmt on changed
  files; git diff --check; verify_id_audit.py; check-principles.py; check-p0-notation.py;
  check-migration-ledger (242); check-data-architecture (307 tables / 3799 columns); check-
  registry-invariants (1205); test_verify_claims 54 OK; build-coverage regenerated locally (81 projects, 3593-row claims ledger); check-architecture-diagram-renders.
- **Audit fixes (`validator-deep` PASS-WITH-FINDINGS, 6 findings)**: removed the destructive
  `trace_links.delete` grant from `programme_architect` (seed org/role-agents/role-text evidence/
  skill; ARCHROLE.1 now asserts the three newly activated roles hold no destructive grant);
  corrected job census in current-state/future-state/plateau-plan (61 jobs, software 42, active 21,
  draft 40) and role doc (system_architect on change-management row; Game mapping sentence;
  three added active roles); rewrote stale 30-kind/SameLayer ArchiMate statements in package
  prior/audit docs, GLOSSARY and strategy-architect skill (61 kinds / registry matrix, dated note;
  ARCHPROF.4 extended); `model-artefacts.py` legacy grandfathering now exact 47 file paths
  (`LEGACY_PERMISSIVE_MODELS`, 244/47 after plateau fix, 267/48 before) in inventory/STATE;
  fail-closed matrix checks in check_model.py, check_business_model.py, plateau_profile_extension.sh
  and arch_programme_model_core.sh. Re-verified: check-skills, check-modelling-skills, agent wiring
  (check + self-test + agent_wiring + agent_wiring_check), PREAG.1–2, ARCHROLE.1–4/LMA.1–3/CMA.1–3,
  ARCHPROF.1–4, ADMC.1–3, META.1–2, BA1.1–1.2, CU9.1–3, PLAT.1–2, ARCH3100.1–2, model-artefacts
  --self-test + CONVEYOR-STRATEGY, architecture_sources, package checkers, early-gate,
  check-principles, check-p0-notation, verify_id_audit, migration ledger (242), data architecture
  (307/3799), registry invariants (1205), git diff --check.
- **Recorded consequence (authoritative)**: 42 projects' source models (47 model files) authored
  under ruleset version 1 carry 244 matrix-illegal edges measured 2026-12-22 after the
  CONVEYOR-PLATEAU fix (267 in 48 files before); they are historical evidence and are
  grandfathered by exact file path in `scripts/model-artefacts.py` (`LEGACY_PERMISSIVE_MODELS`),
  NOT rewritten. The runtime validator (`models.validate`)
  enforces the matrix on every model validated.
- **OPEN / BLOCKED**: no push/PR/GitHub writes (owner); Rust compile/clippy/runtime tests for
  the changed crates (domain/profile, render/xmi+svg, api tests, server model_validate tests)
  pending preflight; migrations 0245/0246 not executed; no live re-seed / procedure publication
  / artefact approval; `served-spec.lock.json` and the walk census / GEMBA-WALK gate evidence
  still stale after the merge (Stream D / walk re-record pending); `design-pack.sh --data` not
  run; `ADM-D-GAP-03/04` and the A/E/H live rows remain open.

- **Stream D (served-spec.lock.json refresh via cargo-guard) — BLOCKED, not done**: two bounded
  `cargo-guard.py build --locked -q -p conveyor-server --bin conveyor` waits (PID 94750 11:23–12:23,
  3600s; 58919 12:31–13:01, 1800s) timed out with `no build slot freed` — both machine-wide slots
  were held continuously by other sessions' long-running guard jobs (never killed: other sessions'
  processes). Nothing was written; `served-spec.lock.json` remains at the 11:52 peer-merge state
  (still stale for WP-14 `models.traceability` bindings and main's 1205 actions), walk census /
  GEMBA gate remain unrefreshed. Next session when a slot is free: run the guard build, then
  `bash scripts/ci/served-spec-lock.sh --binary <repo>/target/claude/debug/conveyor --write`,
  commit `served-spec.lock.json`, re-run `--check` (compares against HEAD after commit), then
  `python3 scripts/build-walk-coverage.py --freeze` (check `--help` for `--baseline`) and re-record
  the walk/GEMBA gate evidence if the freeze changes `docs/evidence/walk-census.json` /
  `apps/walk/data/world.json` / `docs/evidence/rework/GEMBA-WALK-gate.json`.

### Session 19 (2026-12-22) — Phase D Technology Architecture model, legacy models re-authored under ruleset v2, 15 ADM gap rows closed, origin/main merged

Owner decisions (AskUserQuestion, 2026-12-22): session focus = **Phase D model + Phase E**; legacy
models (47 files, 244 matrix-illegal edges) = **re-author under v2**; ADM gap rows = **plan to close
all gaps**; live access = only merge `origin/main` with the shared worktree and claim/update issues
(GitHub issue comments only; no push/PR/live-host work). Shared worktree with peer
`architecture-marketing-buildout` (Stream D blocked on cargo-guard slot starvation, reserved
served-spec.lock.json / walk-census / walk-exemptions / apps/walk/data/world.json / GEMBA-WALK-gate).

- **`cee0f42090` Phase D Technology Architecture model (ADM-D-GAP-03 closed)**: new
  `docs/architecture/conveyor-technology/` project (project_key `CONVEYOR-TECHNOLOGY`, phase d /
  hld, DRAFT offline): model 37 elements / 17 relationships / 3 views — 18 baseline items
  TECH-B-01…18, 12 target items TECH-T-01…12, 1 technology_function, 4 technology_process, 2
  location; views `view-platform-decomposition` (8 edges), `view-processing` (7 edges),
  `view-environments-locations` (2 edges) and 3 bindings (`platform_decomposition`, `processing`,
  `environments_locations`), every edge matrix-legal and of the skill-pinned edge kinds;
  `model-artefacts.py --check --project CONVEYOR-TECHNOLOGY` ok. `ADM-PHASE-ARTEFACTS.json`
  `phase_d.artefacts`: `technology_portfolio` (30 entries, cells TECH-B/TECH-T),
  `application_technology_matrix` (17 cells AT-01…17), `system_technology_matrix` (13 cells
  ST-01…13), `phase_d.model` record; `ADM-PHASES.md` §1.4–§1.7 (gaps renumbered §1.8); new harness
  `scripts/ci/tests/arch_technology_model.sh` ARCHTECH.1–4; `check_adm_phases.py` extended
  (allow non-mandatory Phase D types, phase_d artefacts/model); `adm_phase_coverage.sh` ADMC.1
  extended; ARCHITECTURE-VISION Phase D row, GLOSSARY, TRACEABILITY (k.1), inventory updated.
- **`a80474645f` legacy models re-authored under the ArchiMate 3.2 matrix (owner decision)**:
  244 matrix-illegal edges in the 47 model files of 42 projects converted in place to legal kinds
  (12 edges reversed: 6 `business_function -[realization]-> application_component` →
  `application_component -[realization]-> business_function`, 5 `data_object -[serving]->
  business_actor` → `business_actor -[access]-> data_object`, 1 `application_component -[access]->
  application_service` → `application_service -[serving]-> application_component`); element keys,
  views, relationship keys untouched; `LEGACY_PERMISSIVE_MODELS` and the `model-artefacts.py`
  carve-out removed; 0 illegal edges remain in 124 committed model files; mapping report
  `docs/plans/architecture-buildout/LEGACY-MODEL-REAUTHOR-2026-12-22.md`; inventory §2.2/§5
  updated; live rows / evidence journals not rewritten (republish live-pending).
  `model-artefacts.py --self-test` ok; `--check --project` for every project passes except four
  pre-existing non-legacy failures (PROGRAMME manifest schema programme-model-mirror/v1; STUDIO,
  W2V-GAP, W2V-UI UML models bound to no artefact).
- **`df0561d768` 15 offline ADM gap rows closed by authored content (owner decision)**:
  model `conveyor-target.archimate.json` 143 elements / 263 relationships / 4 views (24 COA
  realization edges: COA-03 C-12/13/14/15 → GO-08/10; COA-04 C-01/06/07/22 →
  GO-01/02/05/06/09/12; COA-05 C-09 → GO-03/05; COA-07 C-08/17 → GO-07/11/12; 11 stakeholder
  `influence` edges; 8 constraint `influence` edges CON-01→AP-09, CON-02→GO-11, CON-03→AP-20,
  CON-04→GO-11, CON-05→AP-13, CON-06→AP-18, CON-07→AP-11, CON-08→AP-06; RQ-04→GO-01,
  RQ-11→GO-11, RQ-12→AP-14 — RQ-05/07/08/10 edges already existed). Phase E: COA-N1…N6 CLOSED
  dispositions (ADM-E-GAP-01…06), candidate_solutions recomputed, `project_context_diagram` (14
  units) and `benefits_diagram` (14 entries) authored (ADM-E-GAP-08). Phase H: nine-block Lean
  Canvas (7 sourced; revenue_streams/cost_structure explicit GAP) (ADM-H-GAP-03). Phase A: RQ
  types assigned with `type_basis` (ADM-A-GAP-03; 11 constraint, RQ-07/09 condition, RQ-13
  delta), `driver_goal_objective` (12 goals) and `solution_concept` (8 entries) authored
  (ADM-A-GAP-07); stakeholder_map entries carry goal pairs (ADM-A-GAP-02). 7 rows remain open
  live-pending: ADM-A-GAP-01, A-06, D-04, E-09, H-01, H-02, H-04. Checkers extended
  (`check_adm_phases.py`, `adm_phase_coverage.sh` ADMC.1–3, `out_catalogue_edges.sh` OUTG.3,
  `check_kpi_heatmap_view.py`), model-count pins updated everywhere (263), package rebuilt via
  `build_package.py`, TRACEABILITY resolution paragraph, ARCHITECTURE-VISION rows A/E/H.
- **`846f226dc5`, `98bf7a6639` doc follow-ups**: 05-model README session-19 closure note; stale
  217/241 model-count statements aligned to 143/263/4 (ADM-PHASES D-03/G-10, VIEWPOINTS,
  README, check_adm_phases docstring, ADMC.1 doc needle).
- **`d96cb6b177` merge origin/main `a3c41e2c1c`** (7d0a37686f registry refresh, 768a84d093 #3372
  foreign-claim refusal, ebeda1ed5d bash 3.2 harnesses, a3c41e2c1c lean-model workflow scope):
  auto-merged clean; early-gate OK.
- **Verified at HEAD (all exit 0)**: early-gate.sh; check_package.py; check_model.py;
  check_adm_phases.py; check_strategy_artefacts.py; check_business_model.py;
  check_kpi_heatmap_view.py; model-artefacts --self-test + --check --project
  CONVEYOR-TECHNOLOGY; arch_technology_model.sh ARCHTECH.1–4; adm_phase_coverage.sh ADMC.1–3;
  out_catalogue_edges.sh OUTG.1–3; archimate_profile_full.sh ARCHPROF.1–4; arch_programme_model_core.sh
  CU9.1–3; plateau_profile_extension.sh PLAT.1–2; business_layer_extension.sh BA1.1–1.3;
  arch3100_architecture_package.sh ARCH3100.1–2; arch_kpi_heatmap_view.sh KPI.1–3;
  table_c_artefacts.sh TABC.1–4; check-modelling-skills.py --all; check-principles.py --root .;
  check-p0-notation.py; check-migration-ledger.py --check; check-data-architecture.py --check;
  check-registry-invariants.py --root . --check; verify_id_audit.py; git diff --check.
- **OPEN / BLOCKED**: no push, no PR, no live-host work (owner); Rust compile/clippy/runtime
  tests pending the next preflight (no Rust change this session except none); served-spec.lock.json,
  walk census and GEMBA gate remain stale (peer Stream D blocked on cargo-guard slots); migrations
  0245/0246 not executed; live publishes/approvals/re-seed pending; design-pack `--data` not run.
  The 7 live-pending ADM rows (A-01, A-06, D-04, E-09, H-01, H-02, H-04) are owner/Board acts.
- **Validator-deep audit (read-only)**: round 1 FAIL — 1 blocking (phase_a gap payload texts A-02/03/04/05/07
  still read open in ADM-PHASE-ARTEFACTS.json while the markdown said closed), 1 medium (stale closure
  statements in README/ADM-PHASES §5/VIEWPOINTS/GLOSSARY/TRACEABILITY/ARCHITECTURE-VISION), 1 medium
  (`check_grounding` passed on any one name word), 2 low (checker summary "0 edges"; vacuous stale check
  in arch_technology_model.sh; model-artefacts comment said "three edges"). All fixed in `13b5471414`
  (closure-state check added for all 24 gap rows; check_grounding requires every name word; TECH-B-01/18
  cite docs/SPEC_V2.md); re-verified at HEAD (all exit 0): check_adm_phases, ADMC.1–3, ARCHTECH.1–4,
  OUTG.1–3, ARCHPROF.1–4, CU9.1–3, PLAT.1–2, BA1.1–1.3, ARCH3100.1–2, KPI.1–3, TABC.1/4, package
  checkers, model-artefacts --self-test, check-modelling-skills --all, early-gate.
- **Validator-deep round 2**: PASS-WITH-FINDINGS — blocking fixed; residual medium/low stale texts
  (README:19, GLOSSARY:110/112/136, TRACEABILITY:145/154-155/460, VIEWPOINTS:32, ADM-PHASES §5
  "15 closed" count) fixed in the follow-up commit; merge-tail check: `test_verify_claims.py`
  was red after merging main's registry (#3200 closed → stale coverage.json); regenerating the
  gitignored build product with `python3 scripts/build-coverage.py` restores 54 OK (no tracked file).

### Session 20 (2026-12-22) — `conveyor-strategy-buildout`: Wave E parallel WPs, C1-D1 Option A, PT-1 measured baselines, C-U6 anchors

Owner decisions (AskUserQuestion, 2026-12-22): remaining streams = **all in parallel** (strategic
architecture residuals, Wave E product code, marketing surface); Wave E depth = **largest first,
more than one WP within the 5-agent limit**; #3342 = **Option A (build C1-D1)**; #3186 = **do the
work to create what is missing, after checking existing repo/worktrees/branches**. Local signed
commits only; no push/PR/GitHub/live writes. Peer `togaf-adm-buildout` kept the TOGAF/ArchiMate
paths and Stream D.

- **1ef8bedaa6 (+8f9f516b5d fixes) WP-A2 C-U6 residual**: model `programme_id`/`portfolio_id`
  through `ModelRecord`/`NewModel`/`ModelPatch`/`ModelOut` + create/update inputs; at-most-one
  anchor validation; tenant-scoped parent resolution (`Parent::Portfolio`); named
  422 `model-anchor-conflict`; tests CU6.10–12 + harness negative fixtures; doc
  `docs/architecture/programme/model-anchor-surface.md`. Audit findings fixed (conflict field
  names, absent-anchor assertions, foreign-anchor update test).
- **c8d68bb643 (+d0c47a3839 fixes) WP-A1 #3342 C1-D1 Option A**: migration
  `0250_improvement_baseline.sql` (six subject kinds, instrument union eval/benchmark/contract
  with required instrument_version, noise band, split digest, pinned refs, metric_threshold
  composite FK, reasoning/evidence, RLS ENABLE+FORCE); `improvements.baseline_upsert|get|list`
  actions + store + tests (contract branch tests added); decision `0042`, plan §6/§7 built with
  the composition proof, acceptance C1.toml description; `c1_baseline_model_decision.sh`
  C1BL.1–2. Audit findings fixed (version required for contract, eval version-null CHECK).
- **591aca4e58 (+8edfff0bba fixes) WP-E1 Wave E.2 sales pipeline (M3)**: migration
  `0247_sales_pipeline.sql` (sales_pipeline, company, contact, contact_company_link G5,
  opportunity, deal, sales_step; RLS; usage_event kind widened `sales_paid_step`); 16 actions
  (`pipeline.*`, `company.*`, `contact.*`, `opportunity.*`, `deal.*`) + store + M3 procedure
  constants + tests WVE.2.1–2.9 + harness. Audit findings fixed (licence HTTP-boundary test,
  contract-gated `deal.open`, approved steps complete on advance/close, self-approval tests,
  wiring doc).
- **a800883529 (+dd0ec3b763 fixes) WP-E2 Wave E.1 conversational SDR**: migration
  `0248_sdr_conversation.sql` (sdr_policy, sdr_conversation_export, sdr_qualification,
  sdr_handover; RLS; no-outbound-send pins); `sdr.policy_set/get`, `sdr.conversation_export`,
  `sdr.qualify`, `sdr.handover` + store + tests WVE.1.1–1.7 + harness with 6 negative fixtures.
  Audit findings fixed (fail-closed checks before existing-handover link; qualification card
  fallback; 404/409 wording; corrected test target; README/doc refresh).
- **5405feb390 (+028d4e9588 fixes) WP-E3 Wave E.7 GTM engine (U8)**: migration
  `0249_gtm_engine.sql` (gtm_plan, gtm_cadence, gtm_run, gtm_run_step, gtm_measurement; RLS;
  canonical `gtm.loop`; stages end at handover); 14 `gtm.*` actions + store + tests WVE.7.1–7.8
  + harness. Audit findings fixed (canonical approval-holds mirror incl. published source doc,
  plan_create approval gate, composite tenant FKs, invocation-unique measurement, procedure
  reuse wording, wiring doc).
- **0dbe772032 #3186 PT-1**: re-probed the retained old-practice data on the strato estate
  (master Postgres 33 DBs; pre-19 dump; `chat_bridge_merqi`; `listmonk`; Twenty CRM PVC backup
  `twenty-pvc-2026-11-18.tgz` sha256 `7bf92229…4ec07c`, restored read-only locally in
  postgres:15; conveyor snapshot). Measured: **BL-01** 3.529 s median (n=4 in 30-day window;
  3.788 s all 13 sessions, chat_bridge_merqi); **BL-03** 8 manual touches (Proefzorg closed
  deal, n=1 non-demo; Merqi demo 7 flagged; seed rows excluded); **BL-04** 0.003223 USD per
  published output (7.115312/2208; incl tool 0.003278); **BL-05** 5.5 failed runs/week
  (2026-11-16..12-14, 22/41 = 0.5366; ops 7 cards/4 dated, 0 marketing-flow-specific);
  **BL-02** stays unavailable (`rmt_marketing` absent from master + pre-19 dump; listmonk
  4 campaigns/5 subscribers/0 views/clicks, no spend). Evidence
  `measurements-2026-12-22.json`; harness PT1BASE.1–2 strengthened (measured baselines require
  `kind=measurement` provenance); owner disposition pending. (This commit also swept 11
  peer-staged ADM Phase F/G files in a shared-index race; content intact.)
- **d89a876a4b (+b9c6d178c6 fixes) integration**: module wiring (actions/store lib.rs, tests/all.rs,
  parity seed_model), migration ledger 247–250 (246 migrations), registry mirrors **1243
  actions / 214 family prefixes**, data catalogue **324 tables / 4031 columns / 28 core / 13
  contexts / 311 force-RLS / 13 globally allowlisted / 225 mutable / 90 append-only / 9
  configuration**, bounded-context rules in `check-data-architecture.py`, architecture.js
  captions + data-full-scope/data-master-metadata diagram re-renders, count pins in
  `data_architecture_review.sh` / `arch_waiver_calendar_fk.sh`; append-only grants for
  improvement_baseline + SDR + contact_company_link/gtm_run_step/gtm_measurement; confidential
  classification for CRM/SDR entities. Peer `242554bef3` refreshed its docs to these counts.
- **Validator-deep**: five audits + integration audit run read-only; one blocking (SDR
  fail-closed handover ordering) and one blocking test mismatch (sales licence assertion) plus
  medium/low findings fixed in the follow-up commits above; A2 served-spec.lock staleness is
  the known pending built-binary refresh (peer cargo-guard build).
- **Verified at HEAD b9c6d178c6 (all exit 0)**: early-gate; merqi Wave E harnesses
  (sales_pipeline, sdr, gtm, definitions); C1BL.1–2; PT1BASE.1–2; CU6.1–12; registry
  invariants (1243); migration ledger (246); data-architecture (324); check-principles;
  check-skills; check-modelling-skills --all; check-p0-notation; verify_id_audit;
  build-coverage --check; data_architecture_review (10/0); PU3.5; MATR.1;
  check-architecture-diagram-renders; rustfmt --check on all touched Rust files;
  git diff --check.
- **OPEN / BLOCKED**: no push/PR/GitHub/live writes; served-spec.lock.json refresh awaits the
  built binary (peer Stream D); Rust compile/clippy/runtime tests (all 40 new actions, model
  anchors, improvements, migrations 0247–0250) pending preflight; migrations 0247–0250 not
  executed; all live acts pending; next queue: Wave E4 proposals/pricing/contracts, E5 locales,
  E6 client-tenant campaigns, E7 U7 retirement prep, A3 data-lineage gaps, A4 data-maturity
  H3-D1–D3, C2 marketing surface gaps (demand-gen sequences, campaign diagnostics, typed CRM
  links, D3 approval policy, doc/code mismatch fixes), C3 web console screens, H1 stale receipt
  regeneration/design-pack --data.

### Session 20b (2026-12-22) — `togaf-adm-buildout`: ADM Phase F/G/Preliminary/C content, ArchiMate matrix cross-check, maturity re-assessment, Stream D refresh

Owner decisions (AskUserQuestion, 2026-12-22): session focus = **all remaining architecture
local work**; ADM content scope = **Phase F + G + Preliminary + Phase C views**; #3342 and #3186
belong to peer `conveyor-strategy-buildout`; local-only (no push/PR/GitHub publish/live writes);
shared worktree with the peer. Peer split agreed over cross-session messages: peer kept Wave E
product code, migrations 0247–0250, #3342 C1-D1 Option A, #3186 PT-1 and the integration
`--write` generators; this session took the package docs, matrix cross-check, maturity pack and
Stream D (served-spec lock, walk census/exemptions, GEMBA-WALK gate, design-pack DATA wiring).

- **`b6d109b07c` merge `origin/main` `16997d2dbf`** (registry refresh) — only
  `docs/design/data/issues.json` conflicted; signed merge commit.
- **`4e7f26ad97` ArchiMate 3.2 matrix cross-check (0 mismatches)**: re-parsed
  `crates/domain/src/profile/archimate.rs` (`ELEMENT_KINDS`, `RELATIONSHIP_KINDS`,
  `MATRIX_TARGETS`, `RELATIONSHIP_MATRIX`, `relationship_allowed`) against the local read-only
  registry source `requirements_management/src/data/archimate/3.2/registry.json` (sha256
  `8f4494b0…`, ruleset `archimate-3.2/archi-5.10.0`): 61 concepts, 11 relationships, 671 rows,
  11,443 allowed triples, 0 missing / 0 extra over the 40,931-cell grid. Committed compact
  snapshot (`registry-matrix.json` sha256 `22674c1f…`, verbatim license notice),
  `scripts/ci/check-archimate-matrix.py` (+ `--self-test`), harness
  `scripts/ci/tests/archimate_matrix_crosscheck.sh` ARCHMTX.1–2 (tampered-triple negative
  fixture). One external Archi URL fetch returned HTTP 404 (recorded limitation; no retry).
- **`96641cac87` prepared Board-pending maturity re-assessment**:
  `docs/evidence/architecture-preliminary/maturity-reassessment-2026-12-22.md` — nine
  dimensions, recorded 2026-11-19 baseline 3/3/3/2/2/2/2/2/1 → proposed 3/3/3/3/2/3/3/3/2
  (nothing above Defined), evidence-cited from committed sources; prepared proposal only (no
  owner/Board row, no `architecture_maturity` row, live-pending via
  `architecture.maturity_assess`). `current-state.md` to-measure items 3/9/10 closed with
  measured facts; harness `scripts/ci/tests/arch_maturity_reassessment.sh` MATR.1 (negative
  fixtures).
- **`71a57e4380` ADM Phase F + Phase G content**: `ADM-PHASE-ARTEFACTS.json` `phase_f`
  (prepared `implementation_migration_plan`, 26 entries IMP-00…04 / WAVE-1…4 / MIG-01…08 /
  PL-01…09; 4 gaps F-01/02 closed, F-03/04 live-pending) and `phase_g` (prepared
  `compliance_review`, 13 entries CR-01…13: six `COMPLIANCE_LEVELS`, review/waiver/PDCA
  calendar, Phase-G gate refusals, governance baseline, prepared #3185 PT-2 acts, contract
  chain; 7 gaps G-01…04 closed, G-05…07 live-pending incl. G-07 coverage 100/153).
  `check_adm_phases.py` extended; `adm_phase_coverage.sh` ADMC.4 with fail-closed negative
  fixtures; gap register 24 → 35 rows (23 closed, 12 live-pending).
- **Preliminary + Phase C content** (11 ADM package files + `adm_phase_coverage.sh` committed
  inside peer commit `0dbe772032` by a shared-index race — content intact, noted): Preliminary
  live-adopted `conveyor-software-delivery` v3 `adm_profile` cited from the read-only receipt
  (36-row receipt vs 47-row seeded standard), 34-term source-quoted terminology register
  TERM-01…TERM-34, architecture capability project plan (5 ARCH projects, MS-01…11, WP-01…28,
  6 roles, 2 capabilities), gaps ADM-P-GAP-01…03 closed / ADM-P-GAP-04…07 live-pending; Phase C prepared
  `conceptual_data` CD-01…10, `logical_data` LD-01…12, `data_dissemination` DD-01…10 under
  seeded c/hld types, gaps C-01…04 closed / C-05…07 live-pending. Gap register 35 → 49 rows
  (30 closed, 19 live-pending); `ADMC.5` with 14 negative fixtures; package rebuilt via
  `build_package.py`.
- **`242554bef3` count refresh to `d89a876a4b`** (peer migrations 0247–0250 + mirrors): 246
  migrations ending `0250_improvement_baseline.sql` (migrate.rs pin 250, next free 0251); 324
  tables / 13 contexts / 4031 columns / 28 core; 311 force-RLS + 13 allowlisted; lifecycle
  225 mutable / 90 append-only / 9 configuration; 730 FK on 285 entities; 1585 glossary terms;
  25 notes; 1243 actions / 214 prefixes. `current-state.md`, `data-architecture-review.md`,
  ADM Phase F/C measured state + checker + ADMC.4/5 pins, maturity pack + MATR.1, inventory.
- **`1b84310c17` design-pack DATA wiring**: ADMC.1–5, ARCHTECH.1–4, ARCHPROF.1–4, ARCHMTX.1–2,
  MATR.1 added to `scripts/ci/design-pack.sh` DATA (258 → 274 commands, parts 91/91/92); pin in
  `scripts/ci/tests/design_pack.sh` updated (`--self-test` 10/0, `design_pack.sh` 45/0).
- **`92f42fdffe` validator-deep round-1 findings closed**: Phase C structured counts
  (LD-03/04/05/06/10/11, DD-09) refreshed and validated against `data-entities.json` (checker
  catalogue cross-check + ADMC.5 tampered-count fixtures); Phase F MIG-08 / ADM-F-GAP-02 carry
  the committed ledger (0250/0251, HEAD d89a876a4b, no b6d109b07c); maturity pack gap register
  49/30/19 with all 19 ids + MATR.1 register pin; TRACEABILITY and inventory; literal
  `live-pending` marker required (five older rows worded open — live-pending); DA-R06 /
  future-state / plateau-plan action counts 1243/214; provenance hashes truthed.
- **`e073b982dd` served-spec.lock.json refreshed**: cargo-guard build
  `build --locked -p conveyor-server --bin conveyor` at `b9c6d178c6` (2m53s after a bounded
  slot wait; BUILD_EXIT=0) + `scripts/ci/served-spec-lock.sh --write` → 1292 operations
  (adds 38 session-20 actions + `media.jeveration_text_to_image`, models.* binding schema);
  `--check` exit 0 against the built binary.
- **`020b8686af` walk census frozen + exemptions**: `scripts/build-walk-coverage.py --freeze`
  → 82 routes / 1243 actions, gaps 0 (updates `docs/evidence/walk-census.json`,
  `apps/walk/data/world.json`); 38 new exemptions in `docs/evidence/walk-exemptions.json`
  (expires 2027-03-22) for the session-20 actions; `walk_grounding.sh`, `walk_coverage.sh`,
  `build-walk-coverage.py --check` exit 0.
- **`1de64312a5` claims ledger rebuilt + GEMBA-WALK gate re-recorded**: `verify-claims.py
  --build` adds the 38 new action rows (branch-test evidence; `--remediate-residuals
  --residual-issue 2997`), re-derives 46 project rows from committed receipts;
  `action-residuals.py --generate` → 197 residuals; `build-coverage.py` regenerated (81
  projects / 34 screens; claims feed digest refreshed). `check-gemba-walk-gate.py --run` exit
  0, 55/55 named checks, evidence `docs/evidence/rework/GEMBA-WALK-gate.json` at HEAD
  `020b8686af`; local stack: `postgres:19` + `redis:8.10.1-alpine` containers on 55432/56379,
  lane binary 246 migrations `migrate --dev-seed`, serve 127.0.0.1:8930 + worker, browser lease
  held/released, containers removed. `--check` exit 0.
- **`43609acd01` integration reds**: `seed-adr-register.py` `DREF_RE` no longer reads a
  hyphen-prefixed code name (`C1-D1` → was claiming SPEC D1); ADR 0042 writes its unrelated
  reference as `D-37`; seed register 41 adr + 69 spec = 110 rows (`--check` OK, `--self-test`
  17/17); pins updated in `seed_adr_register.sh` / `rework_owner_decisions_evidence.sh`
  (fixture pass); home-directory paths scrubbed from matrix cross-check README/verification
  log and the STATE note (check-docs 13/0 after build-docs); `docs/plans/PROGRAMME-PROGRESS.md`
  regenerated (action census 1243/214; T0-REC.4 exit 0).
- **Verified at HEAD `43609acd01` (all exit 0)**: ADMC.1–5; ARCHTECH.1–4; ARCHPROF.1–4;
  ARCHMTX.1–2; MATR.1; check_adm_phases; check_package; check_model; check-gemba-walk-gate
  --check; PU3.5; DATA-DOC.1/3; walk_grounding; walk_coverage; build-walk-coverage --check;
  verify-claims --check; test_verify_claims (54); check-claims-feed; build-coverage --check;
  action-residuals --check; seed_adr_register self-test; rework_owner_decisions_evidence;
  T0-REC.4; build-docs --check + check-docs (13/0); early-gate; git diff --check.
- **Design-pack `--data` (274 commands) at `1de64312a5` (REPORT-ALL)**: 265 pass; 9 reds, all
  traced to peer/live-pending causes and reported to the peer: `register_review.sh`,
  `record_hygiene.sh` (snapshot), `seed_adr_register.sh`, `d100_live_register.sh D100REG.2` —
  `adr-0042` has no `governed_asset(kind='adr')` row in the published design-pack snapshot
  (live `seed-adr-register.py --apply` + publish-data → design-pack-live, outside this session);
  `d100_live_register.sh D100REG.1` — prepared D100 pack pins the pre-0042 109-row / 40-adr
  seed (now 110 / 41; peer-owned pack to refresh); `blog_programme_register.sh` — no-private-refs
  hits in peer evidence packs (`phase-g-compliance-coverage/evidence.json`,
  `pt1-benefit-baselines/{availability-probes.md,measurements-2026-12-22.json}`); `check-docs`
  and PROGDOC.7 fixed in `43609acd01` for my files (later peer WIP docs unindexed); PROGDOC.11
  dossier fixed; later `check-data-architecture` red is peer session-21 WIP in tree.
- **Peer state**: peer session 21 (`architecture-marketing-buildout`) started at `1de64312a5`
  (migrations 0251–0257, new action families, new web routes); it will prepare the offline
  ADR-0042 seed row and record register_review/design-pack --data as live-pending; Stream D
  re-freeze (walk census / claims / served-spec) held for its C3 routes + integration.
- **OPEN / BLOCKED**: no push/PR/GitHub/live writes; Rust compile/clippy/runtime for the
  session-20 actions and migrations 0247–0250 pending preflight; migrations not executed; 19
  live-pending ADM gap rows (A-01, A-06, D-04, E-09, H-01, H-02, H-04, F-03, F-04, G-05…07,
  ADM-P-GAP-04…07, C-05…07); matrix re-assessment Board-pending; ADR-0042 live seed; D100 prepared
  pack 110/41; peer evidence no-private-refs scrub.

### Session 21 (2026-12-22) — `architecture-marketing-buildout`: all remaining local build-out — Wave E.3–E.6, C2 surfaces, A3/A4, C3 screens, H1 receipts/wiring, integration, validator fixes

Owner decisions (AskUserQuestion 2026-12-22): build all four remaining streams locally; Wave E.3 follows
the definition **and adds a dedicated action family**; C3 adds **new web routes + Playwright specs**
(coordinate walk re-freeze with peer); #3186 PT-1 accepts the four measured baselines and sets ambitious
targets (BL-01 ≤ 1.8 s median, BL-03 ≤ 4 manual touches/deal, BL-04 ≤ USD 0.0016/asset, BL-05 ≤ 2.75
failed runs/week; BL-02 unavailable/unset). Local only: no push/PR/GitHub/live writes.

- **Committed locally (signed; session-21 WPs then integration):**
  - `1da3ea8990` **WP-M3 Wave E.5** — migration `0257_locale_catalog.sql` (`i18n_locale`,
    `i18n_catalogue`, `i18n_catalogue_entry`; ENABLE+FORCE RLS, composite tenant FKs, eight-locale CHECK,
    key-complete DB CHECK), store/actions `i18n.catalog_set|get|list`, `i18n.locale_list` (key-complete
    gating, rtl ar/he), `site.plan` closed locale set validation, `site.publish` `<html lang><dir="rtl">`;
    `locales_i18n.rs`, `merqi_wave_e_locales.sh` WVE.5.1–5.4, doc updated live-pending.
  - `09a1574b14` **WP-S2 A4 data-maturity H3-D1/D2** — migration `0252_data_maturity_improvement.sql`
    (trigger enforcing tenant-composite C1 `improvement_baseline` link in systemic `data_incident.evidence`
    without schema drift; assurance-calendar review refs on existing `compliance_obligation`),
    `metrics.data_maturity` read model recomputed read-time over ten dimensions, incident open/close
    validation + retention/classification review refs; `data_maturity.rs`, `data_maturity.sh`
    DATA-MAT.1–3, evidence `docs/evidence/architecture-buildout/data-maturity-h3/`.
  - `ed7ea184cf` **WP-M1 Wave E.3** — migration `0253_proposals_pricing_contracts.sql` (5 tables,
    RLS/tenant composite FKs, `e_signature_claimed` pinned false); 13 actions `pricing.basis_*`,
    `proposal.create|get|list|submit|send`, `contract.create|get|list|submit|send` (approved strategy
    claims only, approved basis+version, distinct-human approval gate, suppression-aware send);
    tests + `merqi_wave_e_proposals.sh` WVE.3.1–3.3; docs/M3 updated with owner new-family ruling.
  - `c9036cedb3` **WP-S1 A3 lineage** — migration `0251_lineage_gap_closure.sql` (`knowledge_retrieval_leaf`
    persisted leaf ids; tenant-composite FKs for `eval_trace.eval_run_id`, `knowledge_retrieval.run_id`;
    typed shape checks for ledger refs; honest polymorphic/external boundaries in `REFERENCE_REGISTRY`);
    query/retrieval persist leaves; lineage closes both gaps and exposes leaf→pack edges; DATA-LIN.6–7.
  - `3134844ff8` **WP-M2 Wave E.4** — tenant B (raisemytickets) and tenant C (commonpractice) strategy +
    brand content packages (32 B + 40 C grounded claims, honest GAPs, live-pending), cross-tenant
    RLS/campaign tests + `merqi_tenant_bc_content.sh` WVE.4.1–4.4.
  - `d73ff173a6` **WP-M4 C2 demand sequences** — migration `0254_demand_sequences.sql` (4 tables);
    `sequence.create|get|list|add_step|enroll|run_step|status` enforcing consent at enroll/run-step,
    suppression, caps/delays, nested dispatch via existing invocation seam; tests + `merqi_demand_sequences.sh`
    SEQ.1–4; M4 docs.
  - `263eb48e96` **WP-M5 C2 campaign diagnostics** — migration `0255_campaign_diagnostics.sql`
    (append-only `campaign_diagnostic` pinned to analyse invocation provenance, read-time measures);
    `campaign.diagnose|diagnostics_get|diagnostics_list`; tests + `merqi_campaign_diagnostics.sh`
    CDIAG.1–3; wave-d/M5B docs.
  - `48ee44fb14` **WP-M8 C3 console screens** — 5 new routes/screens `/sales`, `/marketing`,
    `/strategy/business-model-canvas`, `/strategy/operating-model`, `/strategy/go-to-market` reading
    served actions with four states + honest absence panels; Playwright specs C3UI.1–3; STUDIO-SPEC.
  - `9575dfc71f` **WP-M7 Wave E.6 + doc fixes** — `u7-retirement-parity.json`,
    `scripts/check-merqi-site-retirement.py` (refuses partial (<8 locales)/unproven retirement, checks
    archived helpers/untouched old apps, no live act), `merqi_u7_retirement.sh` WVE.6.1–6.4; fixed stale
    merqi briefs/docs (M0/M2/M6/M7/u8/README).
  - `caaa50472c` **WP-M6 C2 typed CRM links + D3 approval policy** — migration
    `0256_crm_typed_links.sql` (`lead_link` typed lead↔contact/company, primary slots);
    `contact.link_lead|lead_links`, `opportunity.create` requires typed links; `decks.render`/`produce.deck`
    declare `approval_target` (target_decks_render/target_produce_deck = deck/<format>/<sha256>) enforced
    before output/document write (approved approval or in-force earned waiver; default human-only);
    `approval_policies` target-gated; tests + `merqi_crm_links_d3.sh` CRML/D3POL; M3/wave-d docs.
  - `a1c24a53ba` D3 harness/caller alignment (WVD.2 locally-built gate assertions, WVE.2.1 action count,
    parity sweep + deck tests seed earned waivers; support::allow_action).
  - `4d734fa298` **WP-H1 H1** — PT-1 owner disposition + targets in `pt1-benefit-baselines/` (no approval
    row), ADR 0042 offline seed pack `adr-0042-seed/`, D100 prepared pack 109→110 rows, privacy scrub of
    phase-g/pt1 evidence (hosts/keys/paths → role aliases, values/hashes unchanged), Wave E harness wiring
    into design-pack DATA + acceptance TOMLs, stale rework receipts regenerated honestly.
  - `46c16f2652` **integration** — modules wired in actions/store lib.rs + tests/all.rs, migration ledger
    251–257 (`253 migrations match the ledger`), registry mirrors via `--write` **1273 actions / 219
    families**, data catalogue **339 tables / 4221 columns** (15 new tables authored: definitions,
    glossary terms, owners, classifications, retention, bounded contexts; generated data-architecture
    sections, ERD, architecture.js embedded source, data-full-scope/data-master-metadata diagrams
    re-rendered 339/253 + work (70)/knowledge (44)/operations (10)), append-only grants for 7 new
    ledgers, count pins, design-pack DATA 316 (105/105/106) and acceptance checks (M3 CRML/D3POL/C3UI.1,
    M4 SEQ/C3UI.2, M5B CDIAG, M8 C3UI.3, W1 WVE.6), merqi M1/M3/M4/u8 docs.
  - Follow-ups: `6a8d887479` #3185 phase-g Verify section/corrected citations + #3182 claims
    count (3631/30) + WFK pin 257; `25f88569c7` architecture.js 253 migration caption;
    `3deba71afe` deck waivers in produce_run/audit_variants/app_review_family fixtures;
    `ec77431a51` D3 README shipped-caller consequence; `e63785da6d` merqi doc consistency (wiring/counts/
    routes now landed); `037f405c6a` + `b7043fe5b8` rework receipts regenerated (M3/M4/M5B/M8/W1/C2/M6/M7,
    honest snapshot/preflight reds) + W1 web-presence/walk notes; `3b3c0cc26d` u8 Gemba Walk census/room.
- **Peer session 22 (`togaf-architecture-buildout`)**: merged origin/main `e14904175c` at `589399e610`
  (served-spec conflict kept lane side); compile fixes `e9c55835ea` (`PRODUCE_DECK` const;
  `normalize_address` 1 arg); served-spec refreshed from cargo-guard build `e61a61cec9` (1328 ops,
  `--check` 0); walk census re-frozen `d3a44baca4` (87 routes / 1273 actions, 5 new rooms/exemptions,
  game catalogs); claims ledger `47c15e398f` (3661 rows / 227 residuals / 0 await intake); design-pack
  DATA 335 (111/112/112) incl. R04/ARCHVP/REF/ARCHROLE; arch count pins `8c0fd9e601` (253/339/1273);
  GEMBA-WALK gate re-recorded `b25ec07b94` (55/55 at 037f405c6a on fresh pg19+redis stack); docs/pack
  fixes `a01364a0bc`, `56340dd3ff` (roadmap counts, programme-architecture 339, PROGDOC.11); session-22
  streams `8d8b80fb91` (output-standard 93 cats), `6856039df9` (25 ArchiMate viewpoints), `3ee910e32e`
  (18 re-author payloads), `d633faeb08` (R-04 pack).
- **Validator-deep (session-21 diff)**: initial FAIL — 2 compile errors (fixed `e9c55835ea`), served-spec
  stale (fixed `e61a61cec9`), red count/walk/claims/progress harnesses (peer Stream D), plus medium
  architecture.js count (`25f88569c7`), stale receipts (`037f405c6a`, `b7043fe5b8`), stale claims/residuals
  (`47c15e398f`), shipped deck callers now gated (documented `ec77431a51`; tests waived `a1c24a53ba`,
  `3deba71afe`); clean otherwise (tenant isolation, migrations, PT-1 targets/redaction, harnesses).
- **Verified at HEAD `3b3c0cc26d` (all exit 0)**: early-gate; check-migration-ledger (253); check-data-
  architecture (339/4221 clean); check-registry-invariants (1273); check-principles; check-p0-notation;
  verify_id_audit; check-skills (40/4); check-modelling-skills --all; build-coverage --check;
  check-gemba-walk-gate --check; verify-claims --check (3661 obs, 0 await intake); walk_coverage;
  walk_grounding; build-walk-coverage --check (87/1273); no-private-refs; data_architecture_review
  (10/10); data_metadata_management; data_governance_quality; data_lineage (DATA-LIN.1–7); data_maturity
  (DATA-MAT.1–3); WFK.2; PT2GOV.1–3; PF5PAGE.1–3; PT1BASE.1–2; D100REG.1–2; design-pack self-test;
  merqi harnesses WVE.1–8, WVE.2.1–2.9, WVE.3, WVE.4, WVE.5, WVE.7, WVD1–4, WVD2, SEQ.1–4, CDIAG.1–3,
  CRML.1–2, D3POL.1–2, C3UI.1–3, WVE.6.1–6.4, MVDOC.1–4, RPUB.1–2, PIN.1–2, MA.1–2; rustfmt --check on
  all 58 changed Rust files; git diff --check. Design-pack `--data` (REPORT-ALL, 335 commands) from peer:
  330 pass; remaining 5 reds: adr-0042 missing governed_asset row in published snapshot (live seed;
  `adr-0042-seed/` prepared, 3 cmds), `shortcut_rollup.sh` RUP-SHORTCUT.6 stale gate-test pins needing
  cargo/CI run, PROGDOC.11 fixed in `56340dd3ff`.
- **OPEN / BLOCKED**: no push/PR/GitHub/live writes; Rust compile/clippy/runtime tests for session-20/21/22
  code and migrations 0247–0257 pending preflight (server binary compiled by cargo-guard at `e9c55835ea`;
  test targets not compiled); Playwright specs not executed; migrations not executed; live acts pending
  (tenant A/B/C authoring + person approvals, Wave D/E live runs, E.5 published content/external
  `websites` repo, U7 retirement, ADR-0042 live seed + publish, D100 live register, PT-1 live benefit
  rows, 19 ADM live gap rows, maturity Board re-assessment); remaining designed-not-built local items:
  proposal/contract document templates + acceptance flow (e-signature not claimed), M2 fabric-run
  lifecycle (ADR 0037 paused), M6 G1–G3 (owner-pending); `check-standards-coverage.py --check` depends on
  gitignored local build product (published-docs snapshot gaps).
- **DONE**: all session-21 WPs committed locally on `lane/architecture-buildout`; integration/Stream D at
  `56340dd3ff` + `3b3c0cc26d`; tree clean of session-21 work; no push.
- **NEXT (this lane)**: owner approval to push `lane/architecture-buildout`, one bounded preflight check
  (compile/lint/runtime verdict), then `bash scripts/ci/gate-affected.sh` and one non-draft lane PR.
- **NOT THIS LANE**: book product (ruling 29); M2 (ADR 0037); peer TOGAF/ArchiMate architecture paths.

### Session 22 (2026-12-22) — `togaf-architecture-buildout`: capability depth, prepared live-act payloads, Stream D re-freeze, validator-deep audit

Owner decisions (AskUserQuestion 2026-12-22): take **all four** remaining local streams — capability
depth (output-standard categories + templates; full ArchiMate 3.2 standard viewpoint catalogue),
ship-readiness refresh (Stream D), prepared live-act payloads, lane-wide validator-deep audit — with
static gates + harnesses + audit. Local only: no push/PR/GitHub/live writes. Shared worktree with
`architecture-marketing-buildout` (session 21); disjoint files, explicit-path commits.

- **Capability depth:**
  - `8d8b80fb91` **strategic-artefact output standard** — `seed/output-standard.json` 86 → **93
    categories**: the seven LMA-AS-1 gap categories (`business-model-canvas`,
    `target-operating-model`, `go-to-market`, `three-horizon-planning`, `enterprise-continuum`,
    `swot-balanced-scorecard`, `strategic-workshop-sequence`) with grounded templates (unanswered
    cells explicit GAP, `due: false`, no live rows), `governance/standards-coverage.json` entries,
    LMA-AS-1 §4/§5, `architecture-roles-and-capabilities.md` §6, STRATEGY-ARTEFACTS.md, merqi M8/u8
    pins; `architecture_roles_split.sh ARCHROLE.LMA.4` with fail-closed fixtures; evidence
    `docs/evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/`. The
    recorded #3116 Table C category gap is closed locally.
  - `6856039df9` **ArchiMate 3.2 standard viewpoint catalogue** — all **25 registry viewpoints**
    snapshotted (`docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/`, ruleset
    `archimate-3.2/archi-5.10.0`, source sha256 `8f4494b0…`): allowed concepts per viewpoint, 12
    mapped to seeded diagram keys, 13 explicit GAP, edge kinds governed by the profile matrix
    (registry `allowed_relationships: []`; none invented); `archimate-modeller` + `strategy-architect`
    skills; VIEWPOINTS.md §(i); `profile_viewpoints.rs` 25-viewpoint matrix-legality test; harness
    `archimate_viewpoints.sh` ARCHVP.1–3 with tampered-edge negative fixtures.
- **Prepared live-act payloads:**
  - `3ee910e32e` **18 compliance-review re-author payloads** (#3299–#3316) under
    `docs/evidence/architecture-preliminary/p-series-refactor/re-authors/`: only retired SPEC §3
    P-id citations rewritten through `crosswalk.spec_v2_s3`; S06c/S16 replay text explicit GAP; index
    + `re-authors.json`; `p_series_refactor_reports.sh REF.3` with tampered-payload/wrong-mapping
    fixtures; immutable new version, no level change, no waiver, live DB verification pending.
  - `d633faeb08` **R-04 capability catalogue adoption** (#3298) measured satisfied by committed
    sources at HEAD (22 defined / 21 active / C-11 deferred, 7 L1 domains, adoption 2026-12-19, 0
    mismatches): evidence pack `r04-capability-catalogue-adoption/` + `r04_catalogue_adoption.sh`
    R04.1–2 with fail-closed fixtures; no live row claimed.
- **Stream D / integration:**
  - `589399e610` **merge origin/main `e14904175c`** (served-spec.lock.json conflict kept lane side).
  - `e9c55835ea` **compile fixes** surfaced by the cargo-guard build: `deck.rs` declares
    `PRODUCE_DECK = "produce.deck"`; `sequence.rs` calls one-arg `lead::normalize_address`.
  - `e61a61cec9` **served-spec.lock.json refreshed** from the cargo-guard `conveyor` build at the
    merged tree: 1292 → **1328 operations** (`--check` 0).
  - `d3a44baca4` **walk census re-frozen**: **87 routes / 1273 actions** (gaps 0); 5 new session-21
    routes registered in ROUTES (governance room), walk router rows, destinations `sales.js`,
    `marketing.js`, `strategy-rooms.js`, 3 Playwright specs, 5 `@route` feature scenarios, walk-game
    destinations/screens rows (level 8); 30 new-action exemptions (expires 2027-03-22);
    `walk-census.json` + `world.json` regenerated.
  - `47c15e398f` **claims ledger rebuilt** for the 30 session-21 actions: 3661 rows, 30 new action
    rows with evidence objects + delivery-family provenance, action-residuals 197 → **227**,
    coverage refreshed (81 projects / 34 screens, 0 cycles).
  - `4fec94bec2` **design-pack DATA 316 → 335** (111/112/112) incl. ARCHROLE.1–4/LMA.1–4/CMA.1–3,
    ARCHVP.1–3, REF.1–3, R04.1–2; `design_pack.sh` part-size pin updated.
  - `8c0fd9e601` **architecture count pins refreshed** to 253 migrations through
    `0257_locale_catalog.sql` (pin 257, next free 0258) / 339 tables / 4221 columns / 1645 terms /
    326 force-RLS / 789 FK on 301 / lifecycle 233-97-9 / 1273 actions / 219 prefixes / 93 categories:
    ADM-PHASE-ARTEFACTS.json, ADM-PHASES.md, check_adm_phases.py, package docs (build_package.py),
    current-state, data-architecture-review, future-state, plateau-plan, TOGAF inventory,
    Program_Architecture doc, ADMC/MATR/DATA-REV harness pins.
  - `b25ec07b94` **GEMBA-WALK gate re-recorded**: `check-gemba-walk-gate.py --run` exit 0 on a fresh
    local stack (postgres:19 + redis on 55480/56390, lane binary on 8936 with 253 migrations +
    `--dev-seed` + conveyor-test tenant, dev-server on 8932, browser lease held/released, containers
    removed); 55/55 named checks/tests; `--check` 0.
  - `a01364a0bc` **docs/pack fixes**: VIEWPOINTS.md §(i) skill reference made pack-resolvable
    (build-docs refused the `.claude/skills` link); package + docs pack rebuilt (2420 documents).
  - `56340dd3ff` **validator-deep findings closed**: data-maturity-roadmap.md §2.2 counts refreshed
    (339/4221/1645, notes 40/339, comments 73 over 24 migrations, 326/339 RLS, 233-97-9, read-time
    `metrics.data_maturity` noted with the level kept as baseline pending Board re-assessment);
    programme-architecture.md 308 → 339 tables; re-author spec-v2 wording verbatim id-only +
    README citation-form rule; `docs/plans/PROGRAMME-PROGRESS.md` regenerated (T0-REC.4/PROGDOC.11).
- **Validator-deep (session-22 arch diff)**: PASS-WITH-FINDINGS — 2 medium (stale roadmap/programme
  counts) and 1 low (re-author wording) closed in `56340dd3ff`; accepted notes: ARCHVP.1 does not
  recompute the external source sha offline; R04.1 negative fixtures live in R04.2.
- **Verified at HEAD (all exit 0)**: early-gate; check_adm_phases; check_package; check_model;
  check_strategy_artefacts; check_business_model; check_kpi_heatmap_view; ADMC.1–5; ARCHTECH.1–4;
  ARCHPROF.1–4; ARCHMTX.1–2; ARCHVP.1–3; MATR.1; CU9.1–3; BA1.1–3; ARCHROLE.1–4,
  ARCHROLE.LMA.1–4, ARCHROLE.CMA.1–3; REF.1–3; R04.1–2; check-output-standard (+ --self-test);
  check-principles; check-skills (40/4); check-modelling-skills --all; check-p0-notation;
  verify_id_audit; model-artefacts CONVEYOR-STRATEGY + CONVEYOR-TECHNOLOGY; build-coverage --check;
  check-migration-ledger (253); check-data-architecture (339/4221 clean); check-registry-invariants
  (1273); build-docs --check + check-docs (2420 sources, 0 failures); walk_coverage; walk_grounding;
  build-walk-coverage --check --game; walk_read_parity; ui_parity; gate_affected_walk;
  verify-claims --check (3661 obs, 0 await intake); action-residuals --check (227);
  generate-write-bindings --check; check-claims-feed; test_verify_claims (54 OK);
  check-gemba-walk-gate --check; walk_gate_decision; gemba_walk_motivation;
  programme_progress_docs all; rustfmt --check (3 Rust files); git diff --check.
- **design-pack --data (REPORT-ALL, 335 commands)**: 330 pass; 5 reds, all outside the session-22
  diff and reported to the peer: `register_review.sh` / `seed_adr_register.sh` / `record_hygiene.sh`
  — adr-0042 has no governed_asset(kind='adr') row in the published snapshot (live
  `seed-adr-register.py --apply` + publish; prepared `adr-0042-seed/`); `shortcut_rollup.sh`
  RUP-SHORTCUT.6 — T16/T2/T4 gate evidence stale after session-21 shared test/source changes (needs
  gate-evidence.yml `--run` with cargo on GitHub at ship time); `programme_progress_docs.sh`
  T0-REC.4 fixed in `56340dd3ff`. `gate-affected.sh` not run (pre-PR gate; no push this session).
- **OPEN / BLOCKED**: no push/PR/GitHub/live writes; preflight compile/clippy/runtime tests pending
  (server binary built by cargo-guard at `e9c55835ea`; test targets not compiled); migrations
  0247–0257 not executed; live-pending as session 21 (19 ADM gap rows, model/ADM publishes, Board
  maturity re-assessment, ADR-0042 live seed, D100 live register, PT-1 live rows, procedure
  publication, agent rows).
- **DONE**: session-22 streams committed locally on `lane/architecture-buildout`; tree green of
  session-22 work; no push.
- **NEXT (this lane)**: owner approval to push; preflight compile/test verdict; run
  gate-evidence.yml for T16/T2/T4 + live ADR-0042 seed; `bash scripts/ci/gate-affected.sh`; one
  non-draft lane PR.
- **NOT THIS LANE**: MSP and SAFe build-outs (after architecture); book product (ruling 29); M2
  fabric-run lifecycle (ADR 0037).

### Session 23 (2026-12-22) — `architecture-buildout`: modelling-surface hardening, diagram-development procedures, docs/skills alignment, count-pin refresh to `9c0b2c321e`

Owner direction (2026-12-22): use more fresh agents to fully finish the TOGAF/ArchiMate implementation
features; ensure ArchiMate/UML/BPMN/BDD artefacts are aligned; the repo can create/update/analyse/relate
those diagrams; diagram development follows standardised processes naming which diagram is created when
and by whom. Local only: no push/PR/GitHub/live writes. Shared worktree with
`conveyor-architecture-gtm-buildout` (session 23 peer: Merqi/strategy/coverage WPs, migrations
0258–0265, 1327 actions, 357-table catalogue); disjoint files, explicit-path commits (peer's staged
DIAG wiring swept into `a80c54f2ed` acknowledged).

- **Modelling-surface hardening (Rust) — `a80c54f2ed`, `91f6dfbb26`:**
  - `crates/domain/src/profile/viewpoints.rs` (25 registry viewpoints + 5 authored strategy viewpoints,
    `is_known_viewpoint`), exported; `crates/domain/tests/profile_viewpoints.rs`.
  - `crates/domain/src/validate.rs`: FindingCodes `UnknownViewpoint`, `ViewObjectMissingElement`,
    `ViewObjectMissingParent`, `FlowEndpointNotFlowNode`, `DiagramElementNotInFamily` with tests.
  - XMI view metadata carried as a schema-legal XML comment
    `<!-- conveyor-view: viewpoint=...; metamodel=... -->` (percent-encoded) parsed for ArchiMate/UML
    (`crates/render/src/xmi.rs`, `xmi_roundtrip.rs`).
  - `RenderError::XmiLanguage` → typed 422 `wrong_language` with `errors[]` field/code/detail
    (`model/exchange.rs`, `crates/api/src/models.rs`, `model_render.rs`); `binding_report` is
    ArchiMate-only (`not_applicable_bindings`; `model_bpmn.rs`).
  - Compile/clippy/tests pending preflight (no local compile gate). A guarded build run by
    `knowledge_read_models.sh U4.1` surfaced 10 compile errors in the peer's files; peer fixed them in
    `b6a8506005` (not my code).
- **Diagram-development procedures — `a565fa627e`:** new
  `docs/plans/procedures/diagram-development-procedures.md` (24 seeded diagram keys matrix: family,
  seeded phase/plateau, mandatory, when/trigger, lead role, skill, PR-DIAG route, gate; PR-DIAG-01
  ArchiMate 11-step lifecycle, PR-DIAG-02 UML, PR-DIAG-03 BPMN model+procedure routes, PR-DIAG-04 BDD;
  Gherkin `@verify=DIAG.1…6`); new `scripts/ci/tests/diagram_development_process.sh` with fail-closed
  fixtures; LMA/CMA AS-1 cross-refs.
- **Docs/skills alignment and audit fixes — `fdf4182385`:** modeller skills (`archimate-modeller`,
  `uml-modeller`, `bpmn-modeller`, `bdd-delivery`), role skills (strategic/enterprise/domain/system/
  solution/programme/strategy-architect, artifact-taxonomy), `architecture-roles-and-capabilities.md`,
  `artifact-taxonomy-and-metadata.md`, `preliminary-phase-assessment.md`, `harness-role-skills.md`,
  `capability-model.md`, procedures (architecture-and-pm, LMA, CMA, diagram-development),
  `scripts/ci/check-modelling-skills.py`; three fresh-agent audits (Rust, docs/skills alignment, gate
  sweep) drove fixes: empty-entries and distinct-approver false statements, §10.2→§10.1, seed-growth
  wording, mandatory-coverage rule in `check_adm_phases.py` + ADMC.6 negative fixtures, Verify lines in
  the LMA/CMA scenarios.
- **Count pins refreshed to HEAD `9c0b2c321e` — `fdf4182385`:** ADM-PHASE-ARTEFACTS.json, ADM-PHASES.md,
  `check_adm_phases.py`, 05-model README, ARCHITECTURE-VISION/GLOSSARY/TRACEABILITY, package rebuilt
  (`build_package.py`, 33 entries / 31 documents): 357 tables / 13 contexts / 4438 columns / 1704
  glossary terms / 344 force-RLS / 865 FK on 319 entities / lifecycle 238-110-9 / classification
  232-112-12-1 / retention 246-99-10-2 / work 86 knowledge 46 / 260 migrations highest
  `0265_tenant_composite_document_and_board_list_fks.sql` (vector pin 265, next free 0266); gap register
  53 rows (32 closed / 21 live-pending); `current-state.md`, `data-architecture-review.md` (notes on 58
  tables; 74 `COMMENT ON` statements across 25 migrations), `data-maturity-roadmap.md`,
  `plateau-plan.md`, `future-state.md`, TOGAF inventory (1327 actions / 220 prefixes),
  `architecture-and-pm-procedures.md` 1327; harness pins `adm_phase_coverage.sh` and
  `data_architecture_review.sh`; ledger pin checks tolerate rustfmt-wrapped vector tuples.
  `6298dcb6df`: TOGAF inventory §8 session-23 update.
- **Verified local gates (exit 0):** `check_package.py`; `check_adm_phases.py`; ADMC.1–6; MATR.1; PU3.5;
  ARCH3100.1–2; KPI.1–3; WFK.1–2; SKLAS.1–2; MAT.1; SKL.1; ARCHVP.1–3; ARCHPROF.1–4; ARCHMTX.1–2;
  ARCHTECH.1–4; CU6.1–12; CU7.1–4; ARCHROLE.1–4/LMA.1–4/CMA.1–3; DIAG.1–6; `data_architecture_review.sh`
  (10/10); check_model; check_business_model; check_kpi_heatmap_view; check_strategy_artefacts;
  check-modelling-skills `--all`/`--self-test`; check-skills (40/4); check-principles;
  check-registry-invariants; check-migration-ledger (260); check-data-architecture (357/4438 clean);
  verify_id_audit; `build-docs.py` (2427 documents) + `check-docs.cjs` (13 checks, 0 failures);
  early-gate OK; `git diff --check`.
- **OPEN / BLOCKED:** preflight compile/clippy/runtime tests after `91f6dfbb26` pending; CU1.12 walk
  grounding red (54 new census actions absent from `served-spec.lock.json`; needs a binary build +
  `served-spec-lock.sh --write`); peer-scope reds reported to `conveyor-architecture-gtm-buildout`:
  `c1_baseline_model_decision.sh` C1BL.1 negative fixture, `studio_roadmap.sh` REM.2 scope.js drift,
  `architecture_record_invariants.sh` default-pack supersession row `01a25035-037d-7e7c-a58a-9317d5faa1df`;
  21 live-pending ADM gap rows; no push/PR/GitHub/live writes.
- **DONE:** session-23 streams committed on `lane/architecture-buildout` (`a80c54f2ed`, `91f6dfbb26`,
  `fdf4182385`, `6298dcb6df`); my working files clean; no push.
- **NEXT (this lane):** owner approval to push; preflight compile/clippy/tests; served-spec rebuild for
  the 54 new actions + walk grounding CU1.12; peer's C1BL.1/REM.2/record_invariants fixes;
  `gate-affected.sh`; one non-draft lane PR.
- **NOT THIS LANE:** peer's Merqi web-console wiring (uncommitted in the shared worktree at my session
  end); MSP and SAFe build-outs; live publishes/approvals/re-seed.

### Session 23 (2026-12-22) — `conveyor-architecture-gtm-buildout`: marketing/GTM core gaps, architecture depth, web screens, pr-arch acceptance; local only

Owner decisions (AskUserQuestion 2026-12-22): take all four streams plus "actual GTM strategy, icp,
profiling, campaign management"; peer-owned paths coordinate-then-edit directly; build M6 G1–G3,
M2 leftovers and pricing engine locally now; strategic-architecture full depth bottom-up. Local only:
no push/PR/GitHub/live writes. Shared worktree with `togaf-architecture-buildout` (session 23; it
owns the TOGAF/ArchiMate/modelling surface, diagram procedures, seed/** and package docs; split
agreed by message: peer keeps crates/actions/src/model/**, domain validate/profile, render, api models,
modelling-skills checker, procedures, seed, skills, package docs, TOGAF inventory; this session keeps
marketing/GTM crates, migrations from 0258, apps/web, merqi docs, new evidence dirs, model-artefacts fix,
coverage.*, skills-assessment pack, maturity plan, pr-arch tests, harness wiring, artifact_type extent).

- **Foundation/fixes:** `2ac6cff79b` model-artefacts `--check --project PROGRAMME` recognises the
  `programme-model-mirror/v1` schema + fail-closed digest fixture; `25934e30be`, `174075fa62`,
  `a80c54f2ed` wired 100 architecture acceptance scenarios into design-pack DATA (435) and fixed
  CU4.7/CU4.8 fixtures + T17 carrier label; `055bfd7f77` maturity plan input concretized to ARCH-PRELIM
  (`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`), T9 acceptance record extended 41→47 rows, ARCHPROF.4 checks
  three more stale-statement files.
- **WP-CB `fe88bc2c6b` (migration 0258):** campaign-programme spend budget + read-time usage roll-up
  over inference_call/tool_call/usage_event + crossing approval through the existing approvals.* gate;
  invoke/broker refusal before dispatch (429 `campaign_budget_exceeded` / `campaign_budget_approval_required`);
  actions `campaign.budget_set|get|list`, `campaign.usage_get`, `campaign.budget_approval_request`;
  CBUDGET.1–3.
- **WP-IGC `8eee501eae` (migration 0259):** ICP/persona/segment + profiling read (`strategy.icp_set|get|list`,
  `strategy.persona_set`, `strategy.segment_set`, `strategy.icp_match` measured:false/unmeasured),
  governed strategy artefacts for the seven categories (`strategy.artefact_set|get|list`, BMC/operating
  model/GTM/three-horizon/continuum/SWOT-BSC/workshop), campaign management lifecycle (`campaign.update|pause|resume|close|archive|schedule_set|lifecycle_get|target_add|target_list|member_add|member_list|transition_list`);
  ICPGTM.1–3, CAMGMT.1–3.
- **WP-PRICE `fd871bd74f` (migration 0260):** deterministic integer pricing engine (quotes/lines,
  templates) + non-e-signature proposal/contract acceptance (`e_signature_claimed` pinned false;
  `pricing.quote_compute|get|list`, `pricing.template_set|get|list`, `proposal.accept|acceptance_get|list`,
  `contract.accept|acceptance_get|list`); PRICING.1–3; seed template binding prepared only.
- **WP-M5B-M4 `b6d2a22528` (migration 0261):** campaign-performance governed document generator
  (`campaign.performance_generate|performance_report_get|performance_report_list`; sources/window named,
  unmeasured explicit), QC-findings read (`campaign.qc_findings_get`), M4.1 discovery record
  (`discovery.record|get|list` with closed source kinds, server-side consent-record meta check, typed
  crm_company/crm_contact cards, prepared procedure JSON); CPERF.1–3, DISC.1–3.
- **WP-M6M2-COV `6bbbe5cd36` (no migration):** M6 G1–G3 derived reads (`governance.agent_raci`,
  `governance.capability_matrix`, `governance.policy_history`; G4 note), M2 free lifecycle
  (`runs.pause`, `runs.resume`, `runs.regenerate`), coverage.* read family (`coverage.census`, `coverage.read`,
  `coverage.diff`) over tenant rows + committed snapshots (committed
  `docs/plans/merqi/M5T/programme-coverage-snapshot-2026-12-22.json`, not the gitignored build product);
  M6R.1–3, COVR.1–3; M2 docs reconciled.
- **WP-EXTENT `5991b75530` (migration 0263):** `artifact_type.chart_extent` nullable diagram-only
  core/extension (13 core / 6 extension / 28 NULL, grounded in the committed Slide 58 chart; migration 0263
  backfill under NO FORCE); store/actions/tests/harness; EXTENT.1–3.
- **WP-SKILLS `82c8ca74f3`:** prepared skills-assessment pack `docs/evidence/architecture-buildout/skills-assessment-2026-12-22/`
  (6 bound roles + 15 harness skills × 7 categories = 147 cells; 114 proposed grounded, 33 GAP; live-pending,
  no approval rows); SKLAS.1–2 (4 citations re-anchored to peer's edited skill lines).
- **WP-WEB `0bcca4265a`:** strategy rooms now read `strategy.artefact_list|get` (room category incl.
  `target-operating-model`), `strategy.icp_list|get|match`; marketing screen wires campaign lifecycle,
  schedule/targets/members, budget/usage, performance reports, QC findings and pause/resume/close/archive
  controls; sales screen adds ICP profiles; e2e specs updated; WEBREAD.1–3;
  console-screens harness C3UI.2/C3UI.3 updated for the wired reads.
- **WP-PRARCH `986d0b9dd1`:** 14 procedure acceptance Rust test files `crates/actions/tests/pr-arch-01..14.rs`
  with every Verify-named test function (PR-ARCH-01..14), wired into tests/all.rs; harness
  `arch_procedure_acceptance.sh` PRARCH.1–3; evidence note; procedure bodies untouched (mismatches
  reported to peer: coverage.* now served while PR-ARCH-03/05/§5 still `to create`; PR-ARCH-13 step 7
  `projects.update` refuses protected meta; PR-ARCH-08 publish.status wording).
- **Validator-deep audits (two ranges):** first batch findings fixed in `224d532fb8` (0264 tenant-composite
  document FKs + append-only guards on campaign_target/member; icp_match body hash check; paid-gate pin) and
  second batch in `d8a1a0867b` (0265 tenant-composite document FKs on 0260 tables + discovery_record board/list
  FKs; discovery compile fix `get_campaign_management_tx`; consent record requires document.meta.kind;
  harness assertions for 0264/0265/hash/consent; diagram context counts 86/46). Guarded-build compile errors
  fixed in `b6a8506005` (governance_reads moved counts, strategy `ok_or_else` ×3, campaign_performance
  `push_str` borrow, campaign_budget unused import); ledger parsers tolerate rustfmt-wrapped tuples
  (`b0b159b880`, `9c0b2c321e`); BA1.3 7-tuple literal `ac9e4cf2a8`; C1BL.1 negative fixture strips all
  `improvement_baseline` mentions `0bcca4265a`.
- **Integration commits:** `0f75e9f21d` (1299 actions, 350-table/4340-column catalogue, data diagram
  renders, WFK/MATR pins, grants), `82ad441599` (1327 actions / 220 prefixes, 357 tables / 4438 columns /
  1704 glossary, 259→260 migrations through 0265, design-pack DATA 470, pins), `d4a20930b1` (walk census
  re-frozen 87 routes / 1327 actions + 54 exemptions; claims ledger 3715 rows, residuals 281),
  `ac9e4cf2a8`, `0bcca4265a`, `986d0b9dd1`. Final counts: 357 tables / 13 contexts / 4438 columns /
  1704 glossary / 13 allowlist / 344 force-RLS / 865 FK on 319 entities; lifecycle 110-238-9;
  classification 232-112-12-1; retention 99-246-10-2; work 86 / knowledge 46; actions 1327 / 220;
  migrations 260 files, highest `0265_tenant_composite_document_and_board_list_fks.sql`, pin 265,
  next free 0266; ADM gap register 53 rows (32 closed / 21 live-pending).
- **Peer (verified after their commit `fdf4182385`):** `check_package.py` 0; `check_adm_phases.py` 0;
  ADMC.1–6 0; MATR.1 0; ARCHPROF.4 0; PU3.5 0; ARCH3100.1–2 0; `build-docs.py --check` 0 (2428 sources,
  after index rebuild); `check-docs.cjs` 13/13.
- **Verified local gates at HEAD (exit 0):** early-gate; `cargo fmt --all -- --check`; check-data-architecture
  (357/4438 clean); check-registry-invariants 1327; check-migration-ledger 260; check-principles;
  verify_id_audit; check-modelling-skills --all; model-artefacts PROGRAMME + self-test; data_architecture_review
  10/10; design_pack.sh self-test 45/45; all session-23 merqi/arch harnesses (CBUDGET/ICPGTM/CAMGMT/PRICING/
  CPERF/DISC/M6R/COVR/EXTENT/SKLAS/WEBREAD/PRARCH/WFK/BA1/MATR/PU3.5); claims check + feed; walk coverage
  check; rustfmt on touched Rust; git diff --check.
- **OPEN / BLOCKED:** no push/PR/GitHub/live writes; preflight compile/clippy/runtime verdict pending
  (tests source-complete; the guarded build fixed the 10 compile errors); migrations 0258–0265 not executed;
  served-spec.lock.json stale for the 54 new actions → CU1.12 walk grounding needs a binary build +
  `served-spec-lock.sh --write`; `architecture_record_invariants.sh` default pack reports 1 superseded
  contract without successor/terminal reason (`01a25035-037d-7e7c-a58a-9317d5faa1df`, snapshot/live data);
  `studio_roadmap.sh` REM.2 seed-vs-coverage drift (5 ARCH projects + BLOG-B-023-… present in coverage
  record, absent from `seed/programme.json` — peer seed path); `check-standards-coverage.py --check` 27
  snapshot categories (published-doc snapshot gap); ALL live clauses remain live-pending.
- **DONE:** session-23 streams committed on `lane/architecture-buildout`; my working files clean; no push.
- **NEXT (this lane):** owner approval to push; preflight compile/test verdict; served-spec rebuild for
  54 new actions; seed/programme.json ARCH-* rows (peer); service-level BDD subset AS-04/05/07/15;
  `gate-affected.sh` + one non-draft lane PR.
- **NOT THIS LANE:** CONTENT newsletter WP4 (#2944 status:claimed by another lane); UML
  STUDIO/W2V-GAP/W2V-UI binding (needs a component_diagram diagram-type row — peer diagram surface);
  UML 2.5.1 profile extension (crates/domain/src/profile/** peer); MSP/SAFe build-outs; live publishes.

#### Session 23 bug-hunt addendum (2026-12-22, joint with `togaf-architecture-buildout`; local only)

Current counts supersede the row above: **261 migrations** through `0266_campaign_budget_fk_and_role_check.sql`
(0262 deliberately absent, reserved in `s07_schema`), pin 266, next free 0267; catalogue 357 tables /
4438 columns / 1704 glossary / 344 force-RLS / **866 FK on 319 entities**; lifecycle 108 append-only /
240 mutable / 9 configuration; actions **1327 / 220 families**.

- **Pre-push compile (guarded, interactive):** `cargo-guard.py test --locked -p conveyor-actions --test integration --no-run`
  exit 0 (2m44s, 5 warnings; `/tmp/testcompile4.log`); `cargo-guard.py test --workspace --no-run` exit 0
  (0 errors; `/tmp/testcompile5.log`). Compile classes fixed: extra 7th `None` in `models.publish` invoke calls
  (`campaign_management.rs`, `campaign_diagnostics.rs`), `data_maturity.rs` `seed_kata` visibility,
  `DataMaturityDimensionOut` `PartialEq`, `base64::Engine` import (`gtm.rs`), `ActionError.code` `&str` (`sdr.rs`),
  unused warnings (`governance_reads.rs` counts, `m6_m2_reads.rs`, `coverage_family.rs`, `pr-arch-14.rs`).
  Commits `5e4aec7cdb`, `bb03da9fd3`, `1ab836cae0`, `44dfe3bb08`.
- **Runtime audit (validator-deep, read-only) findings fixed in `917c3aefbd`:**
  `campaign.update` budget reference must exist and belong to the same campaign (`budget_missing` /
  `budget_mismatch`, test in `campaign_management.rs`; commit `19e0ed11dc`); `0262` added to
  `RESERVED_GAPS` in `crates/store/tests/s07_schema.rs` (the gap check ran red without it); the four
  `campaign.budget_*`/`usage_get` inputs closed with `deny_unknown_fields` (the usage_get unknown-metric 422
  test otherwise passed); `pricing.template_set` stores inline `body_template` verbatim (trailing newline
  kept); `m6_m2_reads.rs` approval-policy `versioned` assertions set to `true` (0215 has `version`).
- **Served spec:** binary rebuilt with `cargo-guard.py build --locked -p conveyor-server --bin conveyor`;
  `scripts/ci/served-spec-lock.sh --binary <target/claude/debug/conveyor> --write` refreshed only the four
  closed campaign.budget route hashes (1382 operations); `--check` exit 0; `CU1.12` exit 0. Commit `4978a8b05d`.
- **Docs pack:** `python3 docs/design/scripts/build-docs.py` rebuilt; `--check` exit 0 (2429 sources, 0 failures);
  `node docs/design/scripts/check-docs.cjs` exit 0 (13/13).
- **REPORT-ALL `design-pack.sh --data` sweep:** 4 reds, all live/CI-only, none a local-source defect:
  `register_review.sh`, `seed_adr_register.sh`, `record_hygiene.sh` — ADR-0042 has no
  `governed_asset(kind='adr')` row in the published snapshot (live seed + publish pending; prepared pack
  `docs/evidence/architecture-buildout/adr-0042-seed/`); `shortcut_rollup.sh all` RUP-SHORTCUT.6 — content-bound
  gate evidence stale for T16/T2/T4 (`crates/actions/tests/support/mod.rs`, `crates/actions/src/invoke.rs`)
  and GEMBA-WALK (`docs/evidence/walk-census.json`), requiring `gate-evidence.yml --run` on GitHub after push.
- **OPEN / BLOCKED:** no push/PR/GitHub/live writes; runtime test execution and migrations 0258–0266 remain
  preflight/live-pending; the 4 sweep reds above resolve only after push (gate-evidence run) and live seed/publish.
- **NEXT (this lane):** owner approval to push -> preflight compile/clippy/test loop -> `gate-evidence.yml --run`
  for T16/T2/T4/GEMBA -> `gate-affected.sh` + one non-draft lane PR.

#### Session 23 bug-hunt round 2 addendum (2026-12-22, fresh agents; local only)

- **Rust compile:** guarded workspace no-run compile at Rust HEAD `e1f6890459` exit 0, 0 errors
  (`/tmp/compile-final.log`), covering `e42412be8b` + peer `a0dd727bf7` + `e1f6890459`; crate roots
  touched first to clear the shared-target stale rlibs.
- **Runtime fixes:** `e42412be8b` — applied campaign budget increase is consumed once via
  `campaign_budget_applied_at` on approval.meta (status+flag-guarded UPDATE), `assess_budget_tx`
  ignores applied links, re-apply refused 409 `budget_approval_already_applied`, distinct 409
  `budget_approval_already_linked`, test extended (lowering after apply takes effect; reuse refused);
  `pr-arch-03` comment and `s07_schema` reserved-gaps name corrected. `3202b87210` — Marketing screen
  empty-budget state matches the real 404 detail `"no such campaign budget in this tenant"` (stub
  updated).
- **Red fixes:** `5f75f58b5b` — M1 capability-inventory (CI-A51–A90, 90 family rows), disposition
  register (147), benefit baselines (BL-02 `unmeasured`, counts 1327/90/143/38), duplication map;
  `RESID.2` scoped to the pre-sweep 1,140-action corpus (`scripts/claims/pre-sweep-actions.json`
  from `2abc09d919`; full-set exactness stays in `action-residuals.py --check`); RUP-RECORD.2 pin
  57->61 active rows; `proof/classification.json` tree digest recomputed from the genuine
  `svc-31.2` probe record; `merqi/M5T` coverage snapshot refreshed. `2d003638af` — slice-plan
  statuses aligned to the measured register (S03/S09/S10/S20 built->unproven, T18
  proposed->planned). `62877cca05` — stale merqi/evidence action names, paths and line pins. Peer
  `860b94dc3e` — `record-freshness.py --check-seeds` applies the acceptance-manifest pin rule
  (39 reopened projects), FRESH.5 fixtures.
- **Gate evidence (honest local `--run`):** `9d0a9754e5` — T16/T2/T4 evidence regenerated
  (16/16, 19/19, 12/12 named tests) with a lane-unique cargo profile config against a local
  `postgres:19` container; GEMBA evidence (peer commit `e1f6890459`) regenerated via `--run`
  under the browser lease (351 non-deployed Playwright tests, node and shell checks; local walk
  stack used the published image, which is older than this branch — CI `gate-evidence.yml`
  rebuilds from source). `shortcut_rollup.sh all` = 14/14; all four `check-*-gate.py --check` = 0.
- **Docs:** final `build-docs.py` + `--check` 0 failures (2429 sources); `check-docs.cjs` 13/13.
- **Verified green:** `early-gate.sh`; `m1_content_inventory.sh`; `proof_bridge.sh`;
  `record_rollup.sh`; `claims_residuals.sh RESID.1|RESID.2`; `test_record_truth.sh`;
  `merqi_console_screens.sh`; `merqi_web_strategy_reads.sh`; `merqi_verify_docs.sh`;
  `phase_g_compliance_coverage.sh`; `arch_procedure_acceptance.sh`; 27/28 `merqi_*.sh` (the 28th,
  `merqi_m0_registration.sh`, timed out at its build-docs step before the final rebuild).
- **Residual reds (live/snapshot-only, not local source):** `register_review.sh`,
  `seed_adr_register.sh`, `record_hygiene.sh`, `standards_artefact_claims.sh` — ADR-0042
  `governed_asset(kind='adr')` row missing from the manifest-pinned live snapshot (live seed +
  pack publish pending; `d100_live_register.sh` asserts this prepared state);
  `architecture_record_invariants.sh` default pack — superseded contract
  `01a25035-037d-7e7c-a58a-9317d5faa1df` without successor/terminal reason in the live snapshot;
  `check-standards-coverage.py --check` (307 s) — 51 categories missing published docs/subjects in
  the gitignored local snapshot; `governance_rollup.sh` S18 transport needs `CONVEYOR_SSH_KEY`;
  `gate_remediation` needs GitHub; `studio_roadmap` live 401.
- **NEXT (this lane):** owner approval for live seed/publish (ADR-0042 + snapshot refresh) and
  push; preflight compile/clippy/test; then the live/snapshot reds above clear from their source.

### Session 24 (2026-12-23) — `togaf-architecture-buildout`: UML profile, seeded viewpoint types, 25-viewpoint catalogue, service BDDs/proof refresh, ADM local closure + prepared live acts; local only

Owner decisions (AskUserQuestion 2026-12-23): scope = standards + profile depth, service BDD + ADM
content, governance & repository depth; blast radius = full stack incl. Rust + migrations; PR
sequencing = ride PR #3449 (owner paused the PR session and cancelled CI runs so this session
finished first); 13 GAP viewpoints = seed keys AND author spec edge rows; ADM-P-GAP-04/05 = seed
the two standard `artifact_type` rows (`terminology_register`, `project_plan`) now. Local only:
no push/PR/GitHub/live writes. Shared worktree; peer `validate-architecture-lane-pre-push`
(idle/paused) and the strategic-architecture peer told the tree is ours for the session.

**Commits on `lane/architecture-buildout` (from `3a262b510d`):**
- `eae15107da` — UML 2.5.1 profile 10/5 → **25 element kinds / 8 diagram families** (`activity`,
  `state_machine`, `deployment`): `crates/domain/src/profile/uml.rs`, `validate.rs` family
  element kinds, `crates/render/src/xmi.rs` 15 new XMI types + unknown-family report, tests
  `crates/domain/tests/profile_uml.rs` + `xmi_roundtrip.rs`, `uml-modeller` skill, S08 §5.5/§7.2;
  migration **`0286_architecture_standard_diagram_types.sql`** + `seed_standard_tx` **47 → 64**
  rows (ledger 269 → **270** migrations, vector pin **275**, next free **0283**): `component_diagram`,
  `package_diagram`; the 13 ArchiMate 3.2 viewpoint keys (`organization`,
  `business_process_cooperation`, `product`, `application_cooperation`, `application_structure`,
  `application_usage`, `service_realization`, `physical`, `requirements_realization`, `strategy`,
  `outcome_realization`, `resource`, `layered`); `terminology_register`, `project_plan`
  (owner-approved). 39 diagram keys (32 ArchiMate / 6 UML / 1 BPMN); STUDIO, W2V-GAP, W2V-UI
  UML models bound (`model-artefacts.py --check` 0 for all five projects); `model-artefacts.py`
  notation map; `w2v_ui_artefacts.sh` updated. The 13 GAP viewpoints now map to seeded keys with
  authored, matrix-legal edge rows from the ArchiMate 3.2 specification viewpoint tables (159
  segments / 388 triples; 0 illegal; registry snapshot `allowed_relationships: []` limitation
  unchanged); `profile_viewpoints.rs` (endpoint-in-allowed-concepts for the 24 non-layered rows,
  documented `layered` registry exception) and `archimate_viewpoints.sh` enforce it with tampered
  edge negative fixtures. Count pins: 47→64 types, 24→39 keys, DIAG matrix (15 new rows), taxonomy
  metadata, T9 acceptance record, `arch_artifact_type_extent` EXTENT.2 (13 core / 6 extension /
  45 NULL) and `architecture_artifact_type.rs` (64 rows, 20 unmeasured diagrams).
- `78ddfed0d3` — four architecture **service BDDs** under `docs/plans/architecture/services/`:
  `AS-04-benefits.md`, `AS-05-capability-register.md`, `AS-07-models-and-views.md`,
  `AS-15-architecture-board-sitting.md` (16 `svc-04/05/07/15.*` scenarios; all bound in
  `proof/bindings/as-04/05/07/15-*.toml`; every Verify command resolves to a real test/harness);
  service catalogue 14 → **18** BDDs / 30 → 26 deferred; `arch_service_bdd.sh` SVCBDD.1–2.
  Regenerated `proof/contracts/contracts.json` + `proof/lean/Conveyor/Scenarios.lean` (57 → **73**
  contracts, 0 gaps), conformance corpus 14 docs/57 → **18 docs/73 scenarios**, `verdicts.json`
  73 (2 proven / **69 extraction-wall** / 0 unimplemented / 1 contradicted / 1 spec-mismatch;
  16 new verdicts with in-range evidence refs), `conformance.json` via new deterministic
  `scripts/proof/conformance-result.py`, classification evidence 53 → 69 extraction-wall entries;
  `audit-witnesses.sh`, `proof_bridge.sh`, `test_conformance.py`, `test_bridge_report.py` pins
  57→73/14→18; `crates/spec-ir/tests/contracts.rs` pins 14/57→18/73. Procedures doc Verify lines
  for PR-ARCH-01…14 now name `crates/actions/tests/pr-arch-NN.rs::<fn>`; `arch_procedure_acceptance.sh`
  PRARCH.3 and `rcda_procedure_publication.sh` RCDAP.1 assert the created tests; RCDAP harness
  updated to real Verify lines.
- `3304f818e3` — **ADM-C-GAP-06 closed-locally** 2026-12-23: `data-architecture.md` §3.11 authors
  the `organisation` bounded context (21 tables) from `data-entities.json`; ADM gap register
  53 rows = **33 closed / 20 live-pending** (ADM-PHASES, ADM-PHASE-ARTEFACTS, `check_adm_phases.py`,
  `arch_maturity_reassessment.sh` MATR.1 and the maturity reassessment doc updated);
  ADM-P-GAP-04/05 cite the seeded `terminology_register`/`project_plan` types (live artefact rows
  stay live-pending). Prepared live-act pack `docs/evidence/architecture-buildout/live-acts-prepared-2026-12-23/`
  — **143** JSON payloads (schema `conveyor.live-act-prepared/v1`, all `status: live-pending`,
  actions from `actions.json`, no fabricated approval/owner/content_hash/live IDs) covering the 20
  open gaps plus prepared publishes (programme/business/technology models, PR-ARCH-01…14
  procedures, Board acts); `arch_live_acts_prepared.sh` LIVEACT.1–2 with tampered fixtures. Data
  architecture page/diagrams refreshed (270 migrations; `data-full-scope.mmd`/`data-master-metadata.mmd`
  sources + renders; `architecture.js` caption 269→270). Architecture doc pins refreshed
  (TOGAF inventory §9 Session 24 update: 1382 actions / 221 prefixes, 368 tables / 4590 columns,
  64 types, 39 keys, 25 viewpoints / 0 GAP, 18 service docs / 73 scenarios, 270 migrations);
  package rebuilt; `design-pack.sh` DATA wires ADMC.6, studio_roadmap (4), studio_claims (5),
  studio_derived_data_checks (3), db_not_seed_refactor DBT.2+DBT.4, tranche17_activation (3), and
  the new UMLPROF.1–3, STDTPL.1–2, SVCBDD.1–2, LIVEACT.1–2.
- `c92096aa06` — validator-deep round 1 (FAIL: 2 blocking + 4 medium + lows) all fixed: package
  docs migration ids corrected to the real ledger (MIG-01…08 = 0268…0281; Phase D 0281; Phase B
  0271; waiver calendar 0269/0272), 47→64 / 32/21→33/20 in package, skills, maturity doc and
  payloads; EXTENT.3 + artifact-type-extent README current 64-row/45-NULL counts with a
  pre-0275 negative fixture; `w2v_ui_artefacts.sh` restored fail-closed tempdir negative arms
  (unbound model, missing view); negative fixtures added to `togaf_taxonomy_metadata.sh` and
  `rcda_procedure_publication.sh`; `profile_viewpoints.rs` endpoint-in-allowed-concepts check and
  skill notes; live-act README EOF newline; `design-pack.sh` comment; ADMC.5 wording; migration
  0282 header typo; uml-profile evidence note home path scrubbed; design docs rebuilt
  (2451 sources, `check-docs` 13/13).

**Validator-deep audit:** round 1 FAIL — the two blocking findings were the stale design-docs
index (new docs now tracked; `build-docs.py` + `--check` + `check-docs.cjs` re-run green, 2451
sources) and one EOF blank line (`git diff --check` 0 across the range); medium/low findings
fixed in `c92096aa06`. Residual notes: dated historical "at HEAD 6b56c67aa7" measured-state
entries in the package remain historical; `archimate-modeller/SKILL.md` sits at the 240-line
checker ceiling; `CLAUDE.md` § Roles still says "(five diagram families)" — rule file, owner-applied.

**Verified at HEAD (all exit 0 unless noted):** `early-gate.sh`; `git diff --check` over
`3a262b510d..HEAD`; `cargo fmt --all -- --check`; `rustfmt --edition 2024 --check` on touched
files; `check-migration-ledger.py --check` (270); `check-data-architecture.py --root . --check`
(368 tables / 4590 columns / 13 contexts); `check-registry-invariants.py --check` (1382);
`check-modelling-skills.py --all` (39 keys) + `--self-test`; `check-skills.py --check` (40/4);
`check-principles.py --root .`; `verify_id_audit.py`; `check-p0-notation.py`;
`model-artefacts.py --check` STUDIO/W2V-GAP/W2V-UI/PROGRAMME/CONVEYOR-TECHNOLOGY + `--self-test`;
`design-pack.sh --self-test` (10/10); `check_package.py`; `check_adm_phases.py`; `build-docs.py --check`
(2451); `check-docs.cjs` (13/13); `architecture_sources.sh` (527); `archimate_viewpoints.sh`
ARCHVP.1–3; `archimate_profile_full.sh` ARCHPROF.1–4; `archimate_matrix_crosscheck.sh` ARCHMTX.1–2;
`arch_uml_profile_full.sh` UMLPROF.1–3; `arch_standard_diagram_types.sh` STDTPL.1–2;
`arch_service_bdd.sh` SVCBDD.1–2; `arch_live_acts_prepared.sh` LIVEACT.1–2; `arch_procedure_acceptance.sh`
PRARCH.1–3; `adm_phase_coverage.sh` ADMC.1–6; `arch_technology_model.sh` ARCHTECH.1–4;
`arch_kpi_heatmap_view.sh` KPI.1–3; `table_c_artefacts.sh` TABC.1–4; `out_catalogue_edges.sh`
OUTG.1–3; `business_layer_extension.sh` BA1.1–3; `architecture_roles_split.sh` ARCHROLE.*/LMA.*/CMA.*;
`arch_artifact_type_extent.sh` EXTENT.1–3; `data_architecture_review.sh` 10/10; `w2v_ui_artefacts.sh`;
`diagram_development_process.sh` DIAG.1–6; `togaf_taxonomy_metadata.sh` META.1–2;
`rcda_procedure_publication.sh` RCDAP.1–2; `arch_maturity_reassessment.sh` MATR.1;
`arch_phase_model_stale.sh` PGST.1–2; `arch_waiver_calendar_fk.sh` WFK.1–2;
`arch_campaign_anchor_validation.sh` CADR.1–4; `tranche17_activation.sh` T17ACT.1–3;
`proof/audit`: `conformance-corpus.py --check`, `conformance-result.py --check`,
`extraction-index.py --check`, `test_conformance.py` (7 passed), `test_bridge_report.py` (14),
`test_extraction_index.py`; `spec-ir contracts --check`; `programme_progress_docs.sh T0-REC.4`;
`db_not_seed_refactor.sh DBT.2`.

**OPEN / BLOCKED:**
- **Lean verifier records stale (proof job red):** adding the four AS docs changed
  `proof/lean/Conveyor/Scenarios.lean` (sha `fd07a25f…` → `a15b5c9b…`), so the three committed
  `proof/verifier/{svc_10_2_holds,svc_08_2_holds,verify_route_holds}.json` are digest-stale and
  `proof_bridge.sh` / `bridge-report.py --check` / `ingest.py --check` / `certificate.py --all --check`
  exit 1; `proof/classification.json` therefore remains the pre-session 57-scenario file
  (`bridge-report.py --write` refuses until certificates verify). Refresh needs the pinned Lean
  image `conveyor-proof:local` (not present locally; building it is a multi-GB toolchain build):
  `bash proof/scripts/build.sh` → `bash proof/scripts/check.sh` → `bash proof/scripts/verify-slice.sh
  {svc_10_2_holds,svc_08_2_holds,verify_route_holds}` → `python3 scripts/proof/bridge-report.py --write`
  and `--check` → `python3 scripts/proof/ingest.py --check` → `bash scripts/ci/tests/proof_bridge.sh`.
- **Preflight pending:** Rust compile/clippy/tests for the changed crates (`domain`, `render`,
  `store`, `api` tests, `actions` tests, `spec-ir` test) have no verdict until the peer pushes HEAD
  to `issue/3151-architecture-model-chain` (PR #3449) and preflight runs; migration 0282 is not
  executed against PostgreSQL locally (walk-gate/preflight run it).
- **No push/PR/GitHub/live writes this session** (owner). Peer `validate-architecture-lane-pre-push`
  is to push `lane/architecture-buildout` HEAD to PR #3449 and run the preflight compile loop; if
  PR #3449 merges first, these four commits are a follow-up PR.
- **betterleaks Homebrew upgrade broke the shared pre-commit canary:** `/opt/homebrew/bin/betterleaks`
  is 2.0.3 (upgraded 08:12), which dropped `--verbose`/`dir`; `ss_canary` fails machine-wide
  ("CANARY FAILED … rules are not loading") before scanning. Commits ran with the pinned 1.10.1
  binary already present at `~/.local/share/betterleaks-1.10.1/bin` on `PATH` (real secret scan
  ran and passed); the machine-wide hook/binary pin needs owner repair.
- Pre-existing / snapshot reds unchanged: `check-standards-coverage.py --check` (published-doc
  snapshot), `check-data.cjs` hash mismatches, `capability_envelope.sh` ENV-QUEUE-2; all live
  acts (model `models.publish`/content_hash, business-layer views, 14 procedure drafts, Board
  approvals, ADR-0042/D100, #3185 acts, R-04 adoption, 18 re-author payloads, maturity/skills
  adoption) remain live-pending.

**NEXT (this lane):** peer pushes HEAD to PR #3449 → preflight compile/clippy/tests; Lean
verifier refresh + `bridge-report.py --write` + `proof_bridge.sh`; then the live acts from the
prepared pack. **NOT THIS LANE:** strategic architecture/marketing GTM peer work, MSP, SAFe.

### Session 25 (2026-12-23) — `make-architecture-lane-merge-ready`: finish/fix every worktree file for a one-attempt PR merge; local only

Owner assignment: the marketing/GTM session is closed (its worktree is ours too); make every
worktree file complete/correct for a one-attempt merge; **no GitHub publish**; use agents. Owner
decisions: ADR live rows = **operator runs** live seed + design-pack-data refresh (we prepare and
verify the runbook; no live writes); proof refresh = **host Lean (pinned)**; scope = build/finish/fix
all worktree files; Rust = allowed with bounded `cargo-guard.py` check, preflight is the verdict.
Peer `validate-architecture-lane-pre-push` owns PR #3449 push/CI/PR-body mechanics (pushed
`2497565cb1`; stays read-only until handoff).

CI at HEAD `2497565cb1` (runs 51285316799/51285308570/51285316693/51285307950/51285316828/51285316843):
- **Failures:** `policy` + `design-data (1)(2)` + aggregates on ADR-0041/0042 missing from the
  published design-pack-data bundle (+ PU3.5 counts + design-pack partition literal); `preflight`
  failed in `crates/actions/tests/benefits_trace.rs` (5 CU5 tests: `benefits.create` fixture missing
  required benefit-profile fields); `proof` (push + PR) failed at `test_proof_policy.py` on stale
  `Scenarios.lean` verifier digests; **`web-gate` failed 15 Playwright tests (627 passed, 1
  skipped, 25.1m)** (adm 1:
  principles_catalog incomplete 409; marketing 6: click on campaign-management-read hung; CU8
  motivation-strategy 4: benefits.create profile 422; strategy-rooms 3: `getByLabel('Strategy set
  id')` substring collision; studio decks 1: decks.render 403 approval_required after D3 migration
  0256).
- **Green:** walk-gate, walk-game-touch, image (25m), checks-early, checks-fast, secret-scan,
  no-private-refs, pr-contract, classify, design-precheck, design-data (3), design-surfaces,
  CodeQL; preflight fmt + clippy `--all-targets -D warnings`.

**Commits on `lane/architecture-buildout` (local only, signed):**
- `d89de67a79` — PU3.5 counts (`docs/plans/architecture/{data-architecture-review.md,current-state.md}`
  carry exact 270 migration files / 368 tables / 270 migrations); `scripts/ci/tests/design_pack.sh`
  expected partition updated; stale pins fixed (`data-maturity-roadmap.md` 355/368 force RLS; four
  merqi docs 1382 actions / 221 families).
- `1b9c84e4a1` — proof refresh on host Lean: installed pinned elan + Lean v4.36.0 + Aeneas Lean
  backend under ignored `proof/{.elan,.lake,.cache,aeneas-lean,home}`; ran real `verify-lean.py`
  for `svc_10_2_holds`, `svc_08_2_holds`, `verify_route_holds` (records now carry
  Scenarios.lean digest `a15b5c9b…`; axioms standard); `bridge-report.py --write` regenerated
  `proof/classification.json` to **73 scenarios** (extraction-wall 69); certificate/ingest/tests
  green.
- `5cda7d5207` — ADR-0042 operator runbook: records current remote `design-pack-data` =
  `bf709b61bf` (119 adr rows incl adr-0041, missing adr-0042/spec-d100), expected apply
  `created=2 updated=7 unchanged=102 transitions=4`, 121-row read-back, pre-merge staging push and
  post-merge publisher dispatch; `WEBSITE-PROSPECTS/test-pins.json` re-pinned `crm_write_path.rs`
  (`c334f889…`) after main's import change.
- `66106192e4` — `merqi_m0_registration.sh` checks `build-docs.py --check` first (sub-second on a
  current tree; regenerates only when stale) and is wired into design-pack DATA.
- `d79d3fb8ca` — `d100_live_register.sh` accepts exactly three published-pack states: prepared 118
  rows (2 findings), intermediate 119 rows (adr-0041 staged; 1 finding adr-0042), executed 121 rows
  (adr-0041 + adr-0042 + spec-d100 pinned; 0 findings; last spec key spec-d100 numerically); any
  other shape fails closed (21 negatives); `VERIFY_SNAPSHOT` override for temp proofs; D100
  evidence/README/prepared-live-act updated.
- `f56658bce1` — `check-standards-coverage.py` honest offline hardening: snapshot-problem
  diagnostic, `--static-only` tracked-input checks (42 rules / 93 categories / 103 manifest clauses
  / 61 registry checks), exit codes 0/1/2, synthetic offline self-test (25 cases); wired
  `--check --static-only` as 516th DATA command (parts 172/172/172); the 51 published-document
  category gaps remain reported honestly (snapshot/live-dependent).
- `8b2fe9403a` — four Playwright spec repairs: adm.spec.ts artefact metadata + catalogue
  document_id; motivation-strategy.spec.ts complete benefit profile; strategy-rooms.spec.ts
  `strategy-set-lookup` exact locator; studio.spec.ts records + restores the earned
  `decks.render` waiver through `setApprovalPolicy` (D3 gate).
- `c6860b6e4f` — marketing.rs: `set_if_changed` + untracked `schedule_seeded_for` read breaks the
  schedule-prefill Effect's self-feeding RwSignal loop that starved the click (all 6 marketing
  failures); behaviour unchanged.
- `41cfc15b90` — `crates/actions/tests/benefits_trace.rs`: fixture sends the complete six-group
  benefit profile (category, objectives, observable_outcome, kpis, cost, preconditions, risks,
  owner_job_id) + measured_at; action validation unchanged. Verified with
  `cargo-guard.py test --locked -p conveyor-actions --test benefits_trace` using lane-unique
  `--config` for actions/store/domain/actions-derive (shared-target stale rlibs): 10 passed,
  0 failed, exit 0; preflight after peer push is the gate verdict.

**Verified at this session (exit 0 unless noted):** early-gate (multiple); `PU3.5`; `design_pack.sh`
(45/45; one transient precheck failure under peer teardown, rerun green); `design-pack.sh
--self-test` (precheck standalone rc 0); `d100_live_register.sh` on 118-row local + 119-row remote
snapshot (`VERIFY_SNAPSHOT` temp) and simulated 121-row; proof: `bridge-report.py --check`,
`ingest.py --check`, `certificate.py --all --check`, `test_proof_policy.py`,
`test_bridge_report.py`, `test_certificate.py`, `proof_bridge.sh`, `proof_rules.sh`,
`proof_policy.sh`; `check-standards-coverage.py --self-test`, `--check --static-only`;
`check-website-prospects-gate.py --self-test` + `test_audit_website_prospects.py`;
`check-registers.py --self-test`; `check-migration-ledger --check`; `check-data-architecture
--check`; `check-registry-invariants --check`; `check-principles.py --root .`; `check-skills
--check`; `check-modelling-skills --all`; `model-artefacts.py --check --project PROGRAMME`;
`data_architecture_review.sh`; `merqi_m0_registration.sh` (10/10); `merqi_coverage_family.sh`;
`merqi_verify_docs.sh`; rustfmt on `benefits_trace.rs`; `git diff --check`.

**Local reds classified (not CI-fixable here):**
- `capability_envelope.sh ENV-QUEUE-2` (`28 passed, 1 failed`): live GitHub has 35 OPEN `T15` rows
  (relabel to M5A–M5C never persisted); requires live GitHub relabel + registry refresh; harness
  is not in design-pack DATA.
- `architecture_record_invariants.sh` default pack: live/published snapshot contract
  `01a25035-…` superseded with no successor/terminal_reason; requires live repair; the wired
  `declared_action_set` / `self-test` scenarios pass.
- `check-data.cjs` hash mismatches were a stale gitignored manifest; `repin-manifest.py` re-pinned
  5 entries (local, gitignored).
- `check-standards-coverage.py --check` full mode still exit 1 (51 published-document categories
  from the 2026-12-21 snapshot); `--static-only` wired and green.

**Peer / operator handoff:**
- Operator runs ADR live seed (adr-0042 + spec-d100; 7 spec rows updated) + 121-row
  design-pack-data staging push per `docs/evidence/architecture-buildout/adr-0042-seed/prepared-live-act.md`;
  then `policy`, `design-data (1)(2)`, `checks`/`design-pack` aggregates clear.
- `validate-architecture-lane-pre-push`: push the local commits to `issue/3151-architecture-model-chain`,
  run preflight (benefits_trace + marketing.rs) and web-gate (the 15 e2e repairs; not executed
  locally because apps/web/node_modules is absent), update PR body Resume HEAD + ADR-0041→0042
  wording + DoD rows.
- Migration 0282 was executed in CI walk-gate; runtime tests of the Rust fix await preflight.

**NEXT (this lane):** peer push + preflight verdict; operator live seed + design-pack-data
refresh; then PR #3449 merge. **NOT THIS LANE:** 26 deferred service-BDD docs, #2944 newsletter
(claimed elsewhere), MSP/SAFe, M6/M7 owner decisions, book/e-signature.

**Session 25 addendum (validator-deep round 1 → fixes; handoff state):**
- Independent read-only validator-deep over `2497565cb1..e24272e899` returned NO with 3 HIGH +
  1 MEDIUM + lows; all fixed: `76238cc61a` (proof test/docs pins 73/69 vs stale 53/57;
  `check-standards-coverage.py --static-only` still validates verifier registry/manifest names and
  self-test proves a bad registry name fails) and `da2ab7cbb8` (`marketing.rs set_if_changed`
  gains `Send + Sync`; studio.spec comment; D100 evidence/README/prepared-live-act state the
  measured 118-row apply `created=3 updated=7 unchanged=101 transitions=6`, 119-row bundle
  `created=2 updated=7 unchanged=102 transitions=4`; 118 pack 2 ADR findings, 119 pack 1).
  Residual low notes recorded: commit `1b9c84e4a1` message says three standard axioms (verify_route
  record correctly `[]`); NEXT-SESSION state updated to final commits.
- **PR #3449 is CONFLICTING/DIRTY**: its head is `2497565cb1`; `origin/main` moved to `5c9fc1d2ae`.
  Read-only `git merge-tree HEAD origin/main` conflicts: `docs/evidence/rework/T16-sop-gate.json`,
  `docs/evidence/rework/T2-gate.json`, `docs/evidence/rework/T4-coach-gate.json`,
  `scripts/ci/tests/design_pack.sh` (auto-merge touches `crates/actions/tests/support/mod.rs`,
  `docs/design/STUDIO-SPEC.md`, `docs/design/v2.js`, `docs/evidence/agent-wiring/role-text.json`,
  `docs/evidence/rework/GEMBA-WALK-gate.json`, `scripts/check-agent-wiring.py`,
  `scripts/ci/design-pack.sh`). Merge `origin/main` into the lane on the same branch, keep the
  session-25 DATA counts (516 commands, 172/172/172 plus origin's additions), then push.
- Local HEAD `426ef87d67` (+ this ledger edit commit); 13 commits on top of `2497565cb1`; tree
  clean after commit. `design-pack.sh --data` REPORT-ALL sweep (stopped near the end after
  collecting reds) showed only the expected ADR findings (`register_review`, `seed_adr_register`,
  `record_hygiene`) plus the stale-docs checks (`build-docs.py --check`, `check-docs.cjs`,
  `programme_progress_docs.sh` PROGDOC.7) caused by the doc edits — a full `build-docs.py`
  rebuild + check was running at handoff (rerun it if the tree was edited meanwhile; CI design-pack
  rebuilds pages). `cargo-guard` benefits_trace passed 10/10. Preflight/web-gate after push are the
  verdicts.

### Session 26 (2026-12-23) — `make-architecture-lane-merge-ready`: architecture hardening, 44-service BDD corpus, GTM pricing binding, local truth

Owner decisions (AskUserQuestion 2026-12-23): build-out scope = all in parallel (hardening + truth
fixes, 26 deferred service BDD docs, C2 H2/H3 verification, full local runtime validation); append
to `lane/architecture-buildout`; take the closed marketing/GTM session's local leftovers; no push,
GitHub or live writes.

- **WP-A `architecture.artifacts_approve` dual control** (`crates/actions/src/architecture.rs`):
  refuses self-approval with `409 requester_is_approver` (author cannot approve own artefact; legacy
  NULL-author rows allowed), mirroring `contracts_approve`; new test module
  `crates/actions/tests/architecture_artifact_approval.rs`; all self-approving fixtures fixed
  (actions/api/server tests, parity sample, `scripts/model-artefacts.py`,
  `scripts/repair/architecture_record_invariants.py`); new harness `t9_adm_phase_gate.sh ADMP2.4`;
  the two docs' enforcement-gap wording updated. Grant note: no seeded agent allowlist holds
  `architecture.artifacts_approve`; distinct approval is via tenant-admin/delegate principals.
- **WP-B service BDD truth**: AS-31/AS-33 `to create` lines replaced by real
  `cargo test -p conveyor-actions --test integration campaign_lead|sales_lead_order` commands; AS-40
  `a_harness_failure_is_reported_not_half_published` test added in `crates/api/tests/publish_action.rs`;
  AS-40 commands corrected to real integration targets; all 44 service docs' legacy `--test <module>`
  commands normalised to `--test integration <module>` where the module exists (15 docs).
- **WP-C 26 deferred service BDD documents authored** (AS-02,03,09,11,12,13,17,18,19,21,22,23,24,
  26,27,28,30,32,34,35,36,37,38,39,42,44; 4 scenarios each, svc-XX.1–4; 44 docs / 177 scenarios
  total); `service-catalogue.md` 44 delivered / 0 deferred; `arch_service_bdd.sh` pins updated to
  44/177 while keeping negative fixtures; `proof/audit/corpus.json` regenerated (44 sources / 177
  scenarios). **Still pending:** proof contracts/Scenarios.lean regeneration (`conveyor-spec-ir
  contracts`), `proof/audit/verdicts.json` 104 new verdicts, `bridge-report.py`/test count pins,
  `proof/audit/conformance.json`.
- **WP-D/E C2 truth + doc reconciliation**: verified C2 H0–H3 built (0206/0210/0211/0252; 19
  `data.*` actions + `metrics.data_maturity`; harnesses all exit 0); `data-maturity-roadmap.md`
  §3–§5/§10 updated from "proposed/not built" to measured built state (honest gaps:
  `data.crosswalk_set` not served; `data.maturity_read` realised as `metrics.data_maturity`);
  `data_governance.rs` planned copy corrected; C2 docs/inception model stale `crosswalk_set` claims
  fixed; `rcda-practice.md` PR-ARCH-09/10 test truth fixed; P2-09/P2-10 applied to
  `capability-model.md` / `programme-architecture.md`; PR-ARCH-08/13 verified already aligned.
- **WP-F GTM leftover**: `seed/sales-templates.json` (`proposal.default` / `contract.default`),
  idempotent `seed_sales_templates_tx` in `crates/store/src/pricing.rs` + `seed_catalogue` hook;
  M3 step descriptor template binding; `opportunity.step_document` optional `template_key` /
  `template_version` resolving `pricing.template_get` store lookup with typed refusals and composed
  body, metadata `document.meta.template`; tests + `merqi_pricing_acceptance.sh` extended; pricing
  docs updated; `studio_roadmap.sh REM.2` passes 8/8 (ARCH-*/BLOG-* delta is live-snapshot-only).
  `seed/processes/types/crm_lead.yaml` unchanged (its YAML schema has no template field).
- **Commits (local, signed):** `230e4cbfe0`, `1e84e7afad`, `f55117bd73`, `6173409710`,
  `WP-A/F/integration commit` (see git log), plus generated-docs rebuild.
- **Verified:** `arch_service_bdd.sh all` 0 (44/177); `check-p0-notation` 0; migration ledger 270 0;
  registry invariants 1382 0; data architecture 368/4590 0; WP-D harnesses all 0; WP-A/F offline
  harnesses 0; `early-gate.sh` 0 via commit hook.
- **Pending / honest reds:** proof contracts/verdicts/classification stale at 177 scenarios (CI
  proof job; not required); cargo-guard runtime test run waited on saturated build slots and did
  not complete; Playwright not run locally (no cargo-leptos/web bundle build; node_modules and
  Chromium installed); fresh PG19/Redis started but migration run not executed; build-docs rebuilt
  in follow-up commit. No push/PR/GitHub/live writes.

### Session 27 (2026-12-23, evening) — merge-readiness: proof 177, merged main twice, local runtime + web-gate

Owner decisions (AskUserQuestion 2026-12-23): proof bindings for the 104 new service-BDD scenarios =
bind all 104 with full step-level bindings and refresh the whole proof pipeline; local runtime
validation depth = full backend + web-gate. Constraint: **no GitHub publish / push / live writes**
this session. Shared worktree with peer `land-conveyor-worktree-prs` (no overlap; it did not push).

- **WP-1 proof pipeline to 177 scenarios:** 26 new `proof/bindings/as-*.toml` (AS-02,03,09,11,12,13,
  17,18,19,21,22,23,24,26,27,28,30,32,34,35,36,37,38,39,42,44; 45 binding files total; 104 new
  scenarios bound; svc-12.4 is the one named gap because its When step names no action id).
  `conveyor-spec-ir contracts` regenerated `proof/contracts/contracts.json` (44 sources / 176
  contracts / 1 gap) and `proof/lean/Conveyor/Scenarios.lean`; host-Lean verifier records refreshed
  for `svc_10_2_holds`, `svc_08_2_holds`, `verify_route_holds`; `proof/audit/{corpus,verdicts,
  conformance}.json` re-authored (177 verdicts: 2 proven, 174 extraction-wall, 1 spec-mismatch,
  0 contradicted; svc-31.2 re-measured from "contradicted" to extraction-wall on
  `crates/actions/src/campaign.rs:891-970` + `crates/actions/tests/campaign_lead.rs:317-380` and its
  stale witness retired in `9ba9fe967d`); `proof/classification.json` counts proved 2,
  extraction-wall 173, unformalised 1, spec-mismatch 1, contradicted 0; pins updated in
  `scripts/proof/bridge-report.py`, `scripts/proof/tests/*`, `crates/spec-ir/tests/contracts.rs`,
  `scripts/ci/tests/proof_bridge.sh`, `docs/plans/proof-bridge.md`, `proof/README.md`,
  `proof/audit/README.md`.
- **WP-2 docs truth + static sweep:** AS-32/34/35/36/37/38/39 "Deferred service id" lines corrected
  to delivered state; `merqi/coverage-family.md`, `merqi/M5V/video-editor-design.md`,
  `merqi/M5T/inception-analysis.md` stale "(to create)"/`coverage.*` lines fixed (`V2-ROADMAP.md` left
  untouched — pinned by `studio_roadmap.sh ROADMAP-DOC`); local-source design-pack sweep reds fixed
  (`e9900c9f98`: PT2GOV.2/3 evidence line pins, OUTG.3 7 missing assignment edges rel-264..270,
  counts 143/270/4, PRICING.2 fixture `&mut tx`). Snapshot-only reds recorded, not fabricated:
  ADR-0041/0042 `register_review.sh` / `seed_adr_register.sh` / `record_hygiene.sh` (local snapshot
  is 118 rows vs required adr-0042 + spec-d100) and `check-standards-coverage.py --check` full mode.
- **WP-3 backend runtime:** workspace clippy `--all-targets -D warnings` 0 (after fixing shared-target
  stale-rlib wipe by touching `crates/{actions-derive,render,domain}/src/lib.rs`); debug server binary
  built and copied to `/tmp/s27-conveyor-final` (1401 actions; 1296 internal / 105 external;
  `content.newsletter_send` and `architecture.artifacts_approve` verified in `--print-openapi`);
  fresh Docker PG19 `s27-pg` (127.0.0.1:55601) + Redis `s27-redis` (127.0.0.1:56601): 272 migrations
  through `0288_capability_domain_vocabulary.sql`, `--dev-seed`, `--test-tenant fixtures/conveyor-test.json`,
  `--process-catalogue --tenant dev-a`, `--seed --tenant kata` all exit 0; affected integration tests
  passed after fixture fixes (`e84500ea90`): store seed `&mut tx`, sales_pipeline meta arg,
  organisation_loop token arg, pr-arch-09 distinct approver, pr-arch-14 + meetings_console convener
  membership, model_render unknown-XMI construct handling, organisation system_architect active,
  21 seed organisation limits, spec-ir contract verification commands, `served-spec.lock.json`
  refreshed from the merged binary (`4fb73f39c0`, 1458 operations; `--check` exit 0).
- **WP-4 web-gate:** cargo-leptos wasm rebuilt after the merge (fresh 22,425,605-byte bundle; the
  first build reused a stale shared-target wasm); fresh `conveyor_web` DB with 272 migrations + both
  seeds; full Playwright suite under the machine browser lease: run 1 (stale wasm) 613 passed/29
  failed; run 2 after fresh wasm 641 passed/1 failed (cockpit queued-run race, fixed in
  `258a60e4bf`); run 3 640 passed/2 failed/1 skipped (portfolio load/toggle flakes, hardened in
  `1e9f7ad9cf`; note another session force-took the lease mid-run); merged-bundle targeted
  board + tools + portfolio run **60 passed, 0 failed, rc 0** (`/tmp/s27-merged.log`); `adm.spec.ts`
  dual-control approve as distinct reviewer committed `9305b8d855`. A full-suite rerun on the final
  merged bundle was not executed; the pre-merge full-suite failures were the two portfolio specs
  re-verified green in the merged targeted run.
- **Merges of origin/main into the lane:** `38a27a709f` (0fdb51c32f, clean), `ec07fe9384`
  (04748a1b3e, 28 conflicts resolved: policies.rs merge, SPEC_V2_SHA256 32bfe53c…, EXPECTED
  [&str;1401], s07_schema IN_FLIGHT_GAPS empty, early-gate fixture union, keybind scene ids
  SC-01/SC-02, walk-exemptions union 647, data-architecture --write dedupe glossary 1750, walk
  census 88/1401, PROGRAMME-PROGRESS regenerated, T18/M5T kept), `ef5e26a9e8` (7015218a71, claims
  ledger kept at 3,790 rows and refreshed with `verify-claims.py --projects` after an earlier
  `--build` on a conflicted file damaged verdicts — restored from git refs), `9b7b0cc1c2`
  (2c86bfbc41, clean; coverage.js regenerated locally). Migration numbering corrected in `cf5e7f9e5f`
  per repo convention: main's `0267_tenant_service_endpoint_contract_drop.sql` and
  `0268_dev_gate_set.sql` kept; lane's old 0267/0268 renumbered to `0287_skill_assessment_links.sql`
  and `0288_capability_domain_vocabulary.sql`; migrations README Reserved blocks updated (self-dev
  0267–0268, architecture-buildout 0269–0284), next free 0285, ledger 272; `migrate.rs`, 29 files,
  harness pins, ADM Phase C/F measurements (369 tables / 4600 columns / 1750 glossary / 909 FK /
  331 entities / 356 force-RLS / 251 mutable / 244 internal / 258 tenant_lifetime / delivery 57),
  data-architecture review/diagram captions and architecture package rebuilt (`192b5b2ec9`).
- **Commits (local, signed; `6a8c430d49..9b7b0cc1c2`):** `38a27a709f`, `5a05871c4a`, `e01e165097`,
  `af60ea687d`, `e84500ea90`, `e9900c9f98`, `9ba9fe967d`, `9305b8d855`, `258a60e4bf`, `ec07fe9384`,
  `192b5b2ec9`, `cf5e7f9e5f`, `ef5e26a9e8`, `4fb73f39c0`, `1e9f7ad9cf`, `9b7b0cc1c2`,
  `490ec7c269`, `9c22f6c781`, `6de0eef659`, `2cc1bb0ab9`, `fc4c971312`, `1e044b2e5f`,
  `ebc5159084`, `3c3f5eee64` (plus this ledger and generated-docs commits). 396 commits ahead of
  origin/main 0b85cd0257, 0 behind. Two further main merges landed after the first renumbering:
  `1e044b2e5f` (1ce39fff6d — blog publish body/quote fix, which changed
  `crates/actions/src/invoke.rs` and invalidated the rework gate evidence until re-recorded) and
  `3c3f5eee64` (0b85cd0257 — gate-affected string-constant digit fix; clean). Then `29e7ae44c1`
  merged origin/main `f118b11c87` (#3501, which added main's applied
  `0269_tool_timeout_bound_1500.sql`): main's 0269 kept its number and the lane's unmerged
  0269–0284 block was renumbered to 0270–0285 (nine files, headers, migrate.rs vector, README
  reserved block 0270–0285, reservation harness; 273 migrations, highest
  `0288_capability_domain_vocabulary.sql`, next free 0288). `edda31876c` then aligned the ADM
  package, prepared live-act payloads, data-architecture review/current-state/diagram captions,
  procedures action count (1401), store test comments and the affected harnesses (ADMC, MSH, WFK,
  STDTPL, DU4, ARCHTECH, ARCH3100, LIVEACT, OUTG, MATR, PT2GOV, PRICING, SVCBDD, BA, CU4, CU6,
  GOVP, DBT.2, MRES, DATA-DOC.3) with the merged truth; served-spec.lock kept main's
  post-#3501 values (tools.call 162e57…, tools.resume ebb84a…), confirmed by a fresh
  merged-tree conveyor binary built at 23:46 (`/tmp/s28-conveyor`, 1458 operations,
  `served-spec-lock.sh --check` OK); the earlier working-tree refresh that reverted those two
  hashes to the pre-merge values (e51a25…/e3f987…) was produced from a pre-merge binary and
  discarded. Final lane state: 401 commits ahead of origin/main f118b11c87,
  0 behind; the peer session `land-conveyor-worktree-prs` FF-pushed the lane to
  `origin/issue/3151-architecture-model-chain` (PR #3449 carries it; PR body update is left to
  the pushing session because this session's owner constraint forbids GitHub writes).
- **Independent audit (`validator-deep`, read-only, over `6a8c430d49..9b7b0cc1c2`):** verdict NO with
  1 HIGH + 1 MEDIUM + lows; HIGH fixed — `docs/evidence/architecture-preliminary/db-truth-remainder-prepared.md`
  still stated next free migration id 0283 (`db_not_seed_refactor.sh DBT.2` exit 1); now states 0284
  highest / next free 0285 and DBT.2 exits 0. MEDIUM fixed — `docs/plans/architecture/current-state.md`
  coverage counts 54 unproven / 15 planned (was 55/14). LOW fixed — stale 0268/0282 migration comments
  in `crates/store/tests/{capability_domain_vocabulary,s07_schema}.rs`. Left as pre-existing LOW:
  two `proof/audit/verdicts.json` line ranges exceed current file length (`architecture_supersede_entries.rs:84-151`
  vs 148 lines; `meetings_policy.rs:1-166` vs 163) and the cockpit lease-lost branch asserts the running
  row rather than a queued Start button.
- **Verified at HEAD (exit 0 unless noted):** `early-gate.sh`; proof `conformance-corpus.py --check`,
  `bridge-report.py --check`, `ingest.py --check`, `certificate.py --all --check`,
  `conformance-result.py --check`, `extraction-index.py --check`; `action-residuals.py --check`;
  `served-spec-lock.sh --binary /tmp/s27-conveyor-final --check`; `check-registry-invariants.py
  --check`; `check-migration-ledger.py --check`; `check-data-architecture.py --root . --check`;
  `check-principles.py --root .`; `check-skills.py --check`; `check-modelling-skills.py --all`;
  `migration_reservation.sh`; `arch_service_bdd.sh all` (44/177); `test_verify_claims.py`;
  `check-claims-feed.py`; `verify-claims.py --check` (3790 rows, 3090 PROVEN); `build-coverage.py
  --check`; `build-v2-coverage.py --check`; `design-pack.sh --self-test`; `check_package.py`;
  `check_adm_phases.py`; `data_architecture_review.sh`; `PU3.5`, `ADMC.1–6`, `MSH.1–2`, `WFK.1–2`,
  `MATR.1`, `OUTG.3`, `PT2GOV`, `PRICING`; `git diff --check`.
- **Gate evidence refreshed locally at merged HEAD (all four `--check` validators exit 0):**
  T16 SOP (16 tests), T2 decision ladder (22 tests), T4 coach (12 tests) re-recorded via their
  `check-*-gate.py --run` scripts after the `1ce39fff6d` merge changed the bound
  `crates/actions/src/invoke.rs`; the runs used an isolated Cargo profile config
  (`profile.dev/test.package.conveyor-actions.opt-level=2` and
  `conveyor-actions-derive.opt-level=1`) because the foreign `research-capability` worktree's
  proc-macro artifact (emitting `research_deny_guard`) overwrote the shared-target derive rlib
  and broke `conveyor-actions` compilation; GEMBA-WALK (55 named checks/tests: 3 shell scripts,
  7 node test files, full walk Playwright suite) re-recorded under the machine browser lease
  against the merged binary on our own walk env (port 8938, fresh `conveyor_walk27` DB on
  s27-pg with 272 migrations + dev-seed + test-tenant, walk dev server port 8939, `E2E_PG_URL`
  set; earlier attempt failed only because `presence.spec.ts` defaulted to port 55432). Evidence
  commits: `6de0eef659` (T16+T4 pre-merge), `2cc1bb0ab9` (T2 pre-merge), `fc4c971312`
  (GEMBA-WALK), `ebc5159084` (T16+T2+T4 at `1e044b2e5f`).
- **Final `gate-affected.sh` at `3c3f5eee64` (local, `GATE_LOCAL_NEXTEST=1`, fresh PG19/Redis):**
  exit 1 — checks 1a/3/3b/5 offline checks passed, then check 1b refused: `design-pack: FAILED
  (data) — bash scripts/ci/tests/register_review.sh` because the local gitignored snapshot
  `docs/design/data` has 118 ADR rows and lacks `adr-0041` / `adr-0042`
  (`adr_missing_row` P1 ×2) — the documented snapshot-only operator blocker, not a local-source
  red. By fail-fast design checks 1c/1/2/2b did not run inside gate-affected in this invocation;
  the same surfaces were verified separately: workspace clippy 0, 272 migrations + seeds +
  affected integration tests, `served-spec-lock.sh --binary /tmp/s27-conveyor-final --check` 0,
  Playwright full pre-merge + merged targeted 60/60.
- **Pending / external blocker (not fixable in this session):** required contexts `design-pack` / `checks`
  (and `policy`, `design-data`) stay red until the operator runs the live ADR-0042 seed + spec-d100
  and refreshes `refs/heads/design-pack-data` to 121 rows + publishes (runbook
  `docs/evidence/architecture-buildout/adr-0042-seed/prepared-live-act.md`); 20 ADM live-pending
  rows, model/procedure publication, approvals and post-push preflight/web-gate CI verdicts remain
  outside this session. No push, PR edit, workflow dispatch or live DB write was performed.

### Session 28 (2026-12-24, early) — `architecture-buildout` shared worktree: merge `origin/main` `4a736587e2`, live ADR seed 121 rows, GTM leftovers, full local validation; local only

- **Owner assignment (2026-12-23 late):** continue the conveyor TOGAF architecture buildout in the shared worktree `.worktrees/architecture-buildout` on `lane/architecture-buildout`, take over the closed marketing/GTM strategy session's leftovers, use agents, and do ALL remaining local work so PR #3449 can succeed in one attempt; **no GitHub publish this session**. Owner answers: extra architecture scope = role allowlists §7.1 + `svc-12.4` proof binding + `data.crosswalk_set` action; live ADR seed + staging refresh this session; take over the peer's dirty files; **Full** local validation; GTM leftovers **all of it**.
- **Merged `origin/main` `4a736587e2` (11 commits, incl. #3538 `0271_tool_row_timeout_backfill_rls.sql`, #3523/#3537 claims self-heal, #3508 FR retirement, #3530 speech catalogue, #3361 closure follow-up) in merge `3ac1bab42d`; lane migration block moved `0271`–`0287` → `0272`–`0288` (main's 0271 kept).** Follow-up `1145dc4171` aligned the ADM package/checker/`ADM-PHASES.md`, prepared live-act payloads, data-architecture/current-state/TOGAF docs, model manifest sha (`406560069f5f…`), `architecture.js` + re-rendered `data-full-scope`/`data-master-metadata`, evidence READMEs/rollback plan, comments and harness pins (ADMC, WFK, DU4, STDTPL, BA, CU4, CU6, CU9, MSH, GOVP, R04, ARCHVP, DATA-DOC, model mirror, LIVEACT). Migration state: **276** files, highest `0289_produce_qc_result.sql`, vector pin 281, next free 0288; data architecture 370 tables / 4612 columns / 28 core / 13 contexts / 1753 glossary terms / 357 force-RLS; data-architecture ADM measured head `3ac1bab42d`. `9b40743600` trimmed the six future-bundle output rows from the committed claims ledger (main's #3523/#3537 derives published-output rows from the installed index at build time) and added the facts newline; `c9424dcaff` refreshed `served-spec.lock.json` from the merged binary (only `blog.claim_map` changed: `sections`).
- **Merged `origin/main` `a7116cb9d8` (9 commits: #3555/#3535/#3553/#3557/#3552/#3517/#3551/#3540/#3559; no migration changes) in merge `0df641d4d3`; conflicts resolved (design docs and shortcut register take main's 2026-12-23 snapshot text; ADR harness counts keep the lane's 42 sources / 111 rows with main's ADR 0041 + lane ADR 0042); local design pack refreshed from `origin/design-pack-live` `ec3995b681` = bundle `d63966eb6c` (2026-12-23: 2,215 outputs / 313 governed assets / 119 ADR rows / migration 246).**
- **Live ADR seed (owner-authorized) EXECUTED:** `seed-adr-register.py --apply` → `created=2 updated=7 unchanged=102 transitions=4`; read-back 121 rows (adr-0042 approved v3 content `77cc60d0…` id `01a2a4fc-4d12-7706-86a3-9b5ce57130af`; spec-d100 approved v3 `880035c3…` id `01a2a4fc-9cbf-74cc-9a5d-fe40938326ff`); idempotent re-run `created=0 updated=0 unchanged=111 transitions=0`. 121-row bundle `472a5de788f2` staged to `refs/heads/design-pack-data` then rolled back to `d63966eb6c` by the PR #3471 branch policy (`adr_orphan_row adr-0042` until decision sources are on main); local 121-row read-backs (`check-registers.py`, `register_review.sh`, `record_hygiene.sh`, `seed_adr_register.sh`, `d100_live_register.sh`) all green on the 121-row snapshot; runbook status updated; staging re-push pending main.
- **Buildable scope delivered:** six architecture role allowlists reconciled (§7.1); `svc-12.4` proof binding (`ops.k8s_scale`); approval-gated `data.crosswalk_set` action; GTM: `strategy.set_list` + strategy room picker, `gtm.measurement_list|get` / `gtm.run_step_list|get` + `/marketing` panels, `sequence.*`/`discovery.*` reads wired, M4.1 discovery procedure seed, `gtm.loop` template, M3 `pipeline/opportunity/deal/company/contact.list` + `/sales`, `produce.qc` deck-output QC + direct-invocation result read model (`0289_produce_qc_result.sql`), `campaign.qc_findings_get` direct results; three web-only actions exempted in `walk-exemptions.json`; package rebuilt (`check_package.py` PASS) and two data diagrams re-rendered.
- **Runtime/state:** **1412 actions / 221 families**; `served-spec.lock.json` 1469 operations; claims ledger **3807 rows** (3120 PROVEN, 684 UNPROVEN, 2 HONEST-EMPTY, 1 MISSING), 311 residuals; coverage refreshed (81 projects: 14 built / 14 planned / 51 unproven / 1 archived / 1 standing); proof 44 sources / 177 scenarios (2 proved, 174 extraction-wall, 1 spec-mismatch, 0 contradicted); `PROGRAMME-PROGRESS.md` and the study evidence match the refreshed 2026-12-23 bundle `d63966eb6c` (2,215 outputs / 2,805 standards / 313 governed assets).
- **Validated at session-28 HEAD `a1f28ddc17` and the audit-fix commit `4d01eddc3d` (local only; no GitHub writes); after the second merge `0df641d4d3` the design-pack/claims/coverage/docs harnesses and final binary/lock check were re-run (the 301 integration tests were not re-run against main's own blog/walk-game changes):** `cargo fmt --all -- --check` 0; workspace `clippy --locked --workspace --all-targets -D warnings` 0 (after fixing 3 `explicit_auto_deref` lints in `campaign_performance.rs`); fresh PG19 + Redis: all **276** migrations + `--dev-seed` applied cleanly on fresh databases (`conveyor_gemba28`, `conveyor_web28`); server binary `/tmp/s28-conveyor-new2` built from the merged tree; `served-spec-lock.sh --binary /tmp/s28-conveyor-new2 --check` 0 (1469 operations; `campaign.diagnose` after the closed-schema fix, `blog.claim_map` after main's schema change); integration tests (fresh DBs on PG19/Redis): **301 tests across 19 modules/filters passed 0 failed** — `pr_arch_` 55, `architecture_artifact` 13, `architecture_contract` 7, `architecture_phase` 11, `architecture_record` 1, `architecture_super` 2, `architecture_tailor` 6, `campaign_` 30, `gtm` 15, `strategy_capability` 8, `sales_pipeline` 16, `sequences` 7, `discovery` 18, `produce_` 46, `deck_` 34, `generate_deck` 9, `data_governance` 3, `approval_policies` 16, `merqi_tenant_bc` 4 (three initial defects fixed: `campaign.diagnose` closed schema, deck-only `produce.qc` verdict, campaign test key collision; strategy action-count assertions updated to 15; deck-only QC also refuses non-default media requirements); proof checks (`conformance-corpus --check`, `bridge-report --check`, `ingest --check`, `certificate --all --check`, `conformance-result --check`, `extraction-index --check`, six proof test suites, `proof_bridge.sh`) all 0; GEMBA-WALK gate **55/55 exit 0** (shell + node + full 355-test walk Playwright suite; evidence `5b1456a913` at `c9424dcaff` on fresh `conveyor_gemba28`, `E2E_PG_URL`/`E2E_PRESENCE_CLAIM` set); claims `verify-claims.py --check` 0 (3807 rows: 3120 PROVEN, 684 UNPROVEN, 2 HONEST-EMPTY, 1 MISSING), `check-claims-feed.py` 0, `action-residuals.py --check` 0 (311), `test_verify_claims.py` 57 tests OK; ADM/package `check_adm_phases.py` PASS, `check_package.py` PASS (33 manifest entries, 30 mermaid blocks), `ADMC.1–6`, `WFK.1–2`, `DU4.1–3`, `STDTPL.1–2`, `BA1.1–3`, `CU4.1–8`, `CU6.1–12`, `CU9.1–3`, `MSH.1–2`, `GOVP.1–3`, `R04.1–2`, `ARCHVP.1–3`, `LIVEACT.1–2`, `ARCHTECH.1–4`, `UMLPROF.1–3`, `ARCHPROF.1–4`, `ARCHMTX.1–2`, `PU1.1–5`, `PU3.1–7`, `META.1–2`, `PGST.1–2`, `CU7.1–4`, `CADR.1–4`, `ADMP*`, `ARCHROLE.*`, `MAT.1`, `SKL.1`, `MATR.1`, `CU0.1–5`, `CU1.1–12`, `CU5.1–5`, `KPI.1–3`, `PREAG.1–2`, `DATA-DOC` 10/10, `STUD.1–3`, `EXTENT.1–3`, `arch_service_bdd.sh all` (44 docs / 177 @verify), `programme_progress_docs.sh all` (T0-REC.4 and check-v2-progress 147 checks); `check-data-architecture` clean (370 tables / 4612 columns / 28 core / 13 contexts), `check-data-governance` clean, `master_data` 9/9, `data_governance` 4/4, `check-registry-invariants` 1412 actions / 221 families, `check-migration-ledger` 276, `migration_reservation.sh` pass, `check-principles`, `check-skills` (40 skills / 4 agents), `check-modelling-skills --all`, `check-agent-wiring`, all five `model-artefacts --check` projects, `check-programme-model-mirror` ok, `build-coverage.py --check`, `build-v2-coverage.py --check`, `design-pack.sh --self-test` 10/10, `check-data.cjs` 2270 checks, `build-docs.py --check` 0 (2489 sources), `check-docs.cjs` 13 checks, `early-gate.sh` OK; **`apps/web` full Playwright suite (644 tests / 116 specs, fresh `conveyor_web28` with dev-seed + `--test-tenant` + `--process-catalogue --tenant dev-a` + Laya/github/model stubs, port 8950, browser lease): every unique test passed at least once** — chunks 3/5 fully green (119 and 103 passed, 1 skipped), chunk1 124 passed with one cockpit flake that passed 5/5 on re-run, chunk2/4 each 117/119 passed with one duplicate-run failure (`eval-audit`/`prompt-audit` Accept on findings already decided by chunk1's overlapping regex selection; both passed on their first fresh execution), and chunk6's one failure (`tools.spec.ts` assumed the coding toolkit fits in tools.list's 200-row page; main's `erp` toolkit pushed it to page 2) fixed by cursor pagination and confirmed `tools.spec.ts` 11/11; the earlier fresh full run had 327 passed / 0 failed before the external orphan-reaper killed the detached process. **validator-deep round 1** returned NO with 1 high + 1 medium + lows; all fixed in the follow-up commit (stale ADM/payload migration strings, deck-only QC media-requirement guard, remaining stale refs, `tools.spec` pagination) and re-verified; round 2 re-audit returned PASS (remaining LOW: some historical renumber prose stops one step short; fixed for ADM-PHASES/ADM-PHASE-ARTEFACTS, payload histories left as history).
- **Post-second-merge verification (`0df641d4d3` / `a1e7d2abad`, local only):** `cargo fmt --all -- --check` 0; fresh local design pack from `origin/design-pack-live` `ec3995b681` (bundle `d63966eb6c`); `build-coverage.py` ok (81 projects: 14 built / 14 planned / 51 unproven / 1 archived / 1 standing); `build-programme-progress.py` ok (81 projects / 18 tranches / 2,215 outputs / 2,805 standards / 160 open items); `test_verify_claims.py` 57 tests OK on the 3,807-row ledger; `check-claims-feed.py` 0 (3,807 rows, 687 gaps, 3,120 proven); `action-residuals.py --check` 0 (311); `check-registry-invariants` 1412/221; `check-data-architecture` clean; `check-data-governance` clean; `check-skills`, `check-agent-wiring`, `check-principles`, `model-artefacts` all five projects; `check_adm_phases.py` PASS; `check_package.py` PASS; `build-docs.py --check` 0 (2,513 sources); `check-docs.cjs` 13 checks; `check-data.cjs` 2,276 checks after repin; `check_study_freshness.sh` and `study_remeasure.sh` ok; `programme_progress_docs.sh all` T0-REC.4 ok; `check_study_freshness`/`programme_progress_docs` against study-snapshot-2026-12-23; `validator-deep` round 2 PASS (remaining LOW history prose fixed for ADM-PHASES/ARTEFACTS; payload histories left as historical). `gate-affected.sh --no-fetch` (local, `GATE_LOCAL_NEXTEST=1`, remote env unset): checks 1a/3/3b passed; **check 1b REFUSED** at `install-design-pack-data` for the base pin `design-pack-data-at/a7116cb9d8` (tag points at live full-pack commit `ec3995b681`, whose docs tree carries source-rendered pages such as `README.html`/`SPEC.html`/`standards/std-togaf-waiver-*.html` that the 2,247-entry data manifest does not list, so the pin installer rejects the bundle before the design-pack data checks run); 1c–2b therefore did not run inside gate in this invocation, and the same checks were verified separately above (the 301 integration tests were run before the second merge; clippy was run on the merged tree at `4d01eddc3d` and the post-merge source is main's own CI-verified Rust plus no source conflicts). Final server binary built from merged HEAD `3ad4a6e37a` via cargo-guard (`/tmp/s28-conveyor-merged-final`, 1469 operations in `--print-openapi`); `served-spec-lock.sh --binary /tmp/s28-conveyor-merged-final --check` exit 0 (`served-spec lock OK: served-spec.lock.json matches the built document`).


### Session 29 (2026-12-24, midday) — PR #3449 one-attempt merge readiness: PR-pinned design-pack snapshot, DoR tranche rule, origin/main merges + migration renumber 0284–0289, architecture hygiene, GTM leftovers; local only

- **Owner assignment (2026-12-24 midday):** continue in the shared worktree on `lane/architecture-buildout`; use agents; progress the architecture buildout; take over the closed marketing/GTM session's leftovers; prepare the worktree so PR #3449 can succeed in one attempt; **no GitHub publish this session**; ask the owner with real options. Owner answers: gate deadlock = **in-lane gate fixes + tests**; architecture = **hygiene + wire orphan harnesses**; GTM = **all remaining buildables**; validation = **Full**.
- **Merges of `origin/main`:** `978677c5ee` (#3569 `install-design-pack-data` accepts the published full-pack pin tag; #3554 `produce.demo_film`) in `dca4841e2e`; then `49c8d0da1f` (#3579 portal-admin platform routes; #3558 tenant-services slot-sync migration `0272_slot_sync_secret_trigger.sql`) in `bc1645d175`, with the lane block renumbered `0280`–`0289` (main keeps 0272); third merge `c2142093fc` (#3547/#3556 Bevy walk game; #3561/#3575 PR body contract — template `Verify` column, story closing-line tolerance, body-edit trigger, `pr_body_check.sh`) in `93ab8e983c`, clean; fourth merge `266bb7ac39` (#3574 cadence evidence query guard; #3578 queue-alarm sweep gate; #3570 wave-2 closure residuals — T7 PROVEN, RECON.14) in `e2a1232b7e`, clean, with `20d13dfc9f` making RECON.14 follow the active study snapshot named by `programme_progress_docs.sh` (2026-12-24) while keeping the 2026-12-23 base figures. Follow-up `e71b1e2bef` aligned 137 files (migrate.rs, README reserved blocks, reservation harness 277, the `capability_domain_vocabulary` include_str path, 18 harness pins, 12 diagram re-renders, ADM package + regenerated ALL-DOCUMENTS/MANIFEST, prepared live-act payloads, data-architecture generated files). State: **284 migration files, vector pin 289, next free 0288**; 1412 actions / 221 families; 370 tables / 4612 columns; 1,469 lock ops; `served-spec-lock.sh --binary /tmp/s29-conveyor --check` 0 on the merged binary; `cargo fmt --all -- --check` 0.
- **Gate-deadlock fixes (owner-approved, in-lane, tested):** `77a41025bf` tracked pin file `docs/evidence/design-pack/pin.json` (`design-pack-pin/v1`, bundle `472a5de788f219bd330c2f09bc829bb02a6f560f` = the 121-row live-seed bundle) read by `resolve-design-pack-data.sh` before the base-tag walk; the pinned commit must be reachable from either staging candidate (`refs/remotes/origin/design-pack-data` or local `refs/heads/design-pack-data`; `7f847397a2`); `3b13cc9e5c` makes an unreachable/absent pin warn and fall through to the base-tag walk (self-expiring override; a malformed pin still exits 1). DPPIN.7–12. `aec8727c1d` DoR tranche rule: a `review_missing` flag is resolved when `authorisation_review_id` names a `continue` review of the tranche or its previous tranche (mirrors `assert_project_tranche_authorised_tx`); TRANCHE.1 acceptance case, TRANCHE.2 refusal kept (fixture 15 unlinked). Local `pr_contract.py` against the live issue #3067 body + PR body exits 0 on the 121-row snapshot.
- **Local reds fixed:** `60cd485c35` ignored-tests registry/harness (35 occurrences / 28 attributes / 7 prose; the retired svc_31_2 witness); `c57bd2dba2` proof `contracts.json` regenerated for the 16 edited AS docs + classification tree digest (Scenarios.lean unchanged; host-Lean verifier records still valid); `ba81489f60` T16/T2/T4 gate evidence re-recorded at the merged tree (cargo-guard shim; 16/22/12 tests exit 0).
- **Architecture hygiene:** `084b26c432` wired orphan harnesses into design-pack DATA (`togaf_taxonomy_metadata.sh META.1–2`, `togaf_artefact_instances_evidence.sh`, `standards_artefact_claims.sh` — green on the 121-row snapshot), refreshed TOGAF gap-inventory counts/pins and stale prose (resource-gap-analysis, architecture-maturity-model), CLAUDE.md uml-modeller row (8 diagram families / 25 element kinds). All `absent-buildable` rows closed; 20 ADM rows live-pending.
- **GTM leftovers:** `a9f7f24fcc` M3 sales procedure template `sales.m3` in `seed/content-produce-procedures.json` (29 procedures; tests in `crates/actions/tests/sales_pipeline.rs` + extended `merqi_wave_e_sales_pipeline.sh` WVE.2.6/2.9, 14 fixtures); invoice disposition recorded (designed, not built — `erp.invoice_*` target, owner decision pending; `merqi_pricing_acceptance.sh` PRICING.3 asserts it); doc truth fixes (skills framework, preliminary assessment, content-production newsletter row, web-console-wiring strategy set list); CONTENT WP2/WP4 harnesses wired into design-pack DATA.
- **Study evidence re-measured:** `149f4c23f1` new `docs/evidence/study-snapshot-2026-12-24/` (121-row bundle: 2,215 documents, **315 governed assets**; every other figure unchanged), `Program_Architecture_and_Benefits_Realization.md` §5/§8, `PROGRAMME-PROGRESS.md` regenerated, `programme_progress_docs.sh` 2026-12-24 path; PROGDOC.9 / `study_remeasure.sh` / T0-REC.4 green.
- **Validated at the ledger HEAD (local only; no GitHub writes):** workspace clippy `--locked --workspace --all-targets -- -D warnings` 0 three times (pre-third-merge after touching stale shared-target render/domain rlibs; at `93ab8e983c` in 9m46s; at the fourth-merge tree `20d13dfc9f` in 14m19s including shared-target lock wait — only pre-existing manifest unused-dependency warnings each time); merged-tree binary `/tmp/s29-conveyor` (1,469 operations; served-spec lock `--check` 0); fresh PG19 `s29-pg` + Redis `s29-redis`: `scripts/db-roles.sql`, **282 migrations + `--dev-seed`** (277 applied, max version 283), `--test-tenant fixtures/conveyor-test.json`, `--process-catalogue --tenant dev-a`, `--seed --tenant kata` all exit 0; proof checks (`conveyor-spec-ir contracts --check`, six `--check` scripts, six test suites, `proof_bridge.sh`) 0; T16/T2/T4 evidence checks 0; `gate_evidence_refresh.sh all` 0; `shortcut_rollup.sh all` 14/14; `ignored_tests_honesty.sh all` 0; ignored-tests 35/28/7; `check-registers.py --check` 0 findings / 121 adr rows on the installed pinned bundle; `seed_adr_register.sh`, `register_review.sh`, `record_hygiene.sh`, `d100_live_register.sh` 0; claims `verify-claims.py --check` 0 (3807 rows), `check-claims-feed.py` 0, `action-residuals.py --check` 0 (311), `test_verify_claims.py` OK; `check-registry-invariants` 1412/221, `check-migration-ledger` 277, `check-data-architecture` clean (370/4612), `check-skills` 40/4, `check-agent-wiring`, `model-artefacts --check` all six projects, `build-coverage --check`, `build-v2-coverage --check`, ADM package `check_adm_phases.py` + `check_package.py` PASS, `data_architecture_review.sh` 10/10, migration_reservation, WFK/DU4/CU1/CU4/CU6/CU9/BA/MSH/GOVP/ARCHTECH/ARCHVP/ARCHPROF/ADMC/PGST/LIVEACT/ADMP/SVCBDD harnesses, `design_pack.sh --self-test` 10/10, `design-pack.sh` harness, `check_gemba-walk-gate.py --check` 55/55, `build-docs.py --check` (2,523 sources after the fourth merge) + `check-docs.cjs` 13/13 after rebuild, `early-gate.sh` 0, `git diff --check` 0; `PACK_DATA_PIN=1 DESIGN_PACK_REPORT_ALL=1 bash scripts/ci/design-pack.sh --data` at `20d13dfc9f`: 528 commands, **525 passed / 3 failed**, the three failures all the same transient cause — the ledger was edited after `build-design-pack` rendered the docs index (`programme_progress_docs.sh all` PROGDOC.7 build-docs/check-docs, `node docs/design/scripts/check-docs.cjs`, `python3 docs/design/scripts/build-docs.py --check`: NEXT-SESSION/STATE changed since index); `check-data.cjs` 2,276 checks passed; after the final ledger rebuild the three pass; targeted integration tests on the compiled merged test binary (sales_pipeline, demo_film, service_endpoint_probe/slot_sync_followup/truthfulness, content_newsletter) **68 passed / 1 failed in 756 s**; the one failure is environment-only on m4 — `demo_film_ffmpeg::real_ffmpeg_demo_film_burn_in_and_custom_loudness` panics with `No such filter: 'subtitles'` because `/opt/homebrew/bin/ffmpeg` 9.1 has no libass (`ffmpeg -hide_banner -filters | grep -c ' subtitles '` = 0); the test and action are main's #3554, untouched by the lane.
- **Independent audit (`validator-deep`, read-only): PASS** across pin, tranche, migrations, ignored-tests, proof/classification, study freshness, T16/T2/T4, M3, harness wiring, merge survival, counts. One finding fixed in `d540423ae9`: `_tranche_authorisation_review` now requires `programme_id` on both rows and equality for the previous-tranche link (SQL NULL fails closed), compares `tenant_id` across tranche/review/previous tranche when present, fixtures carry `programme_id`, and TRANCHE.1/2 add matching-tenant positive + unrelated-programme, non-continue, missing-programme_id and foreign-tenant negatives; resolver header text aligned to the committed self-expiring fallback; `validator-fast` re-verified the fix (PASS). Residual notes: `preflight_affected_tests.sh` PFAFF.3/4 (main-owned, unchanged) can exceed its 12 s wall budget under host load — `ci_wiring.sh` timed out once under load and passed alone; a pin may name an older bundle commit reachable from the staging tip (by design: the pinned sha is explicit and manifest-verified).
- **Open / next session:** no push, PR edit or issue write this session. Before pushing the lane: the operator pushes the pinned bundle commit `472a5de788f219bd330c2f09bc829bb02a6f560f` to `refs/heads/design-pack-data` (force-with-lease; runbook `docs/evidence/architecture-buildout/adr-0042-seed/prepared-live-act.md` §4b) so CI's `resolve-design-pack-data.sh` accepts the pin — the newest base tags `design-pack-data-at/ac2f0305aa` (bundle `a19769362f`) and `design-pack-data-at/c2142093fc` (bundle `a538e79a73`) still carry **119 ADR rows with no adr-0042**, so the staging push stays required until the post-merge publisher runs; then FF-push `lane/architecture-buildout` HEAD → `issue/3151-architecture-model-chain` (clears the CONFLICTING state), apply the prepared PR body update (`/tmp/s29-pr-3449-body-update.md`, validated with `pr_contract.py` at the merged HEAD including #3561's `Verify`-column rules), let preflight/web-gate/checks run; after merge dispatch `design-pack-publish` with `data_ref=refs/heads/design-pack-data` (§4c) and run `python3 scripts/ci/check-study-freshness.py --live`. Full Playwright was not re-run: `apps/web` has 0 file changes since the session-28 full-suite validated tree (`4d01eddc3d..HEAD`); the live/web acts remain live-pending.

### Session 30 (2026-12-25) — PR #3449 merged, b9b96 deployed (284 migrations), live ADM acts executed, release receipt filed

- **Ship:** PR #3449 MERGED 2026-12-25T02:57:09Z as `b9b96f98498a9100e40c5ad7c14a1a578d8c70e9` (all 9 required contexts green on head `4e9c811cbf`; merge queue ci/walk/web success; code-owner approval recorded by georgiedekker; source branch `issue/3151-architecture-model-chain` deleted). Main push run 51713154762 success (image job success).
- **Deploy:** image `sha256:554abea0beb74c5bcb2cc744ce914001ffbe0a34db9104282cf3858a2e8b12bf`; `CONVEYOR_GIT_SHA=b9b96f98...`; migrator log `migrations applied and runtime grants re-applied`, `migrations: 284`; `architecture.profile_get` standard 64 rows including `terminology_register`, `project_plan`, `technology_portfolio`, `conceptual_data`, `principle_derivation`; `/health` and `/health/ready` 200. Later main commits `eed4db4e81`, `5c60e87679`, `e1da7b1dc8` deployed over it (now image `sha256:31956946...`); b9b96 remains an ancestor.
- **Release receipt:** `docs/evidence/RELEASE-b9b96f98498a9100e40c5ad7c14a1a578d8c70e9.md` + `docs/evidence/v4-release-receipt-b9b96f98.json` (validator: 8/8 probes PASS, rollback 165s drill); attached to PR #3449. Live-act evidence in `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/` (README + machine JSON).
- **Live acts executed and read back:** A-01 SoAW `01a2ab51-01d4-7076-9b2f-655f40470ccb` live; H-02 request_for_architecture `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` live (both approved by distinct human approver under Board decision/delegation `01a2757e-5905-778d-bf46-25155d50a106`); PROGRAMME model `01a2ab51-cb22-77fb-acf9-c52f017375ac` published `2bceed08d382…` (156/230/4) + Board decision; CONVEYOR-TECHNOLOGY model `01a2ab51-d8f7-7e13-b522-4c76cce01a3c` published `f2eb045224e4…` (37/17/3) + Board decision; **31 architecture artefacts approved** (A-06 4, B-04 4, C-05 3, C-07 1, D-04 7, E-09 4, F-04 1, G-06 1, H-04 2, P-GAP-04 1, P-GAP-05 1, P-GAP-07 2), each with composed document + distinct approver + Board decision (readback in `s30-live-readback.json`: ARCH-PRELIM 20/20, ARCH-PRINCIPLES 2/2, ARCH-DATA 4/4, ARCH-BIZ 5/5); **12 P-series refactors** documents.update v1→v2 (S06,S06b,S06d,S08,S10,S11,S13,S15,S17,S19,T17,T19F; 5→5 citation replacement, 0 stale, reviews unchanged, check-principles rc 0; issues commented, reopened by issue-integrity pending linked PR; 6 remain live-pending with reasons).
- **Refused / live-pending (no fabrication):** BL-04 baseline on B10 refused 409 `benefit_change_required` (approved profile with complete placeholder baseline needs an approved change request; BL-01/03/05 B8 collision unique reference; BL-02 unavailable) — #3186 commented, open; CONVEYOR-STRATEGY model synced + validated but publish refused 422 (329,083 bytes > 262,144 revision cap); its Board decision refused 409 (needs published revision); diagrams/catalogues B-04 created from prepared payloads without model binding; artifact documents remain compose drafts (`documents.publish` 409 approval_required, no gate opened); A-01/H-02 remaining design-board open, F-03/F-04/G-05/H-01/procedures/waiver templates left live-pending with exact reasons in README.
- **Post-merge defect:** `design-pack-publish` runs 51713154865 / 51717510980 / 51720228978 failed DBT.2 under `fetch-depth: 2` (cannot see seed-script deletion commit `5a7d02ddd5`); open PRs #3648/#3647 already fix it; duplicate hotfix PR #3651 / issue #3650 closed/deleted. `design-pack-live` remains 1635d215ed71 pending that fix; `check-study-freshness.py --live` not re-run after publish failure. Also noticed local inventory prose stale counts (TOGAF-ARCHIMATE-GAP-INVENTORY §3.1 `1412`/`282`/`277`/next free `0288`; data-maturity-roadmap `282 files`) — follow-up docs cleanup.

### Session 31 (2026-12-25) — merge `origin/main`, 512 KiB model cap, ERP invoice bridge, CONTENT WP3/WP5, truth sweep, ARCH-* companion projects; local only (no push)

- **Merge:** `origin/main` `e1da7b1dc8` (post-PR #3449 squash `b9b96f9849`) merged into the lane at
  `6244962f7e`; one add/add conflict in `STATE.md`, resolved keeping the Session 30 section; baseline
  checkers 0. Owner answers (AskUserQuestion, 2026-12-25): raise the model revision cap to **512 KiB**;
  **build CONTENT WP3 + WP5**; **wire the sales-acceptance → ERP invoice bridge**; **author the
  ADM-F-GAP-03 plateau rows from plateau-plan**. Owner rule: **no GitHub publish this session** (no
  push, PR, issue/label/comment or workflow writes) and no live DB/host writes.
- **Commits (merge `6244962f7e` → `489193801d`, then gate-evidence + this ledger):**
  - `2f503d9572` `REVISION_CONTENT_MAX_BYTES = 512 * 1024` in `crates/domain/src/model.rs` (+ boundary
    tests, `s08_models` fixture, harness literals, docs); the CONVEYOR-STRATEGY business model
    (329,083 B) fits the cap; the committed published model JSON was not edited.
  - `b079020ada` prepared live-act authoring: PR-ARCH-01..14 structured procedures fields, F-04/G-05
    contract bodies, H-01 changes.payload, ADM-F-GAP-03 plateau rows; `LIVEACT.3` + fixtures.
  - `12ee7a0eef` invoice bridge: migration `0291_sales_acceptance_invoice_bridge.sql`,
    `erp.invoice_from_acceptance` (one tx: draft `erp_contract` + receivable invoice), refusals and
    `sales_invoice_bridge.rs` tests, PRICING.4; docs truth (PR #3449 is CI-verified/deployed; the
    bridge is local, preflight-pending).
  - `7485a542b2` gap register from session-30 evidence: **42 closed / 11 open**; PROGRAMME and
    CONVEYOR-TECHNOLOGY model mirrors published; `check-programme-model-mirror.py` and harness pins.
  - `c00f1e1356`, `e346a9c645`, `76b4191671` CONTENT WP3: `media.qa_page` runner, `content.qa_record`
    + QA gate, `content.build_verify` sandboxed build/verify, tests and `content_wp3.sh`.
  - `686f668fa5` CONTENT WP5: prompt/checklist pack + 8 roles in `seed/role-agents.json`,
    `content_publication` card type + `content.publication` workflow, `content.page_list/get`, web
    `/content` workbench screen, walk `/content` disposition + spec, tests and `content_wp5.sh`.
  - `300f46aedd` registry/media-kind/parity/test-module/design-pack DATA wiring for the 6 new actions;
    `6b0f1ee5da` `docs/design/data/actions.json` **1419**, served-spec lock **1485 ops**, walk census
    **89 routes / 1420 actions** with the `/content` route and exemptions.
  - `0cf746a2ea`, `9704b4b9cc`, `52cf4ffdfd` measured pins (286 migrations / 4613 columns / 1419
    actions), PRICING.3 needles, claims ledger **3819 rows** (3,121 PROVEN / 695 UNPROVEN / 2
    HONEST-EMPTY / 1 MISSING), 606 bindings / 209 residuals; `b3dfaeb9b6` stale-doc truth sweep.
  - `6b4fe88ee7` validator and design-pack findings: `pub mod content;`, parity `expecting` wrappers,
    workflow manifest count, real `content.build_report/1` shape, PRICING wording, docs rebuild,
    `PROGRAMME-PROGRESS.md` regenerated (3,819 claims rows, 1420 actions / 221 families), 1413→1419
    sweep, 8 content role texts recorded live-pending in `role-text.json`, qa_page internal-link field
    rename (no-private-refs), db-truth remainder 0290/0291, STDTPL.1 ledger pin 290, V2-ROADMAP
    standing-queue heading, current-state-domains re-render (light+dark+stamp).
  - `489193801d` ARCH-BIZ / ARCH-DATA / ARCH-PRELIM / ARCH-PRINCIPLES companion manifests, models,
    bindings, notation determinations and offline evidence READMEs + `"value_stream_stages":
    "archimate"` in `NOTATION_BY_KEY`; peer `t10-safe-record-closure` cherry-picked it as
    `25c8c0a989` and reported #3654 coverage green on bundle `ff33a12d02`.
- **Validation (local, measured):**
  - `bash scripts/ci/early-gate.sh` 0; `cargo fmt --all -- --check` 0; `git diff --check` 0; `bash
    scripts/ci/push-check.sh` 0; `bash scripts/ci/served-spec-lock.sh --binary /tmp/s31-conveyor
    --check` 0 (1485 ops).
  - Server binary `/tmp/s31-conveyor` built via cargo-guard at `76b4191671` (286 migrations; 0
    warnings); later edits are tests/docs and the qa_page field rename — preflight pending (no push).
  - Static harness sweep `/tmp/s31-sweep.sh`: 79/80 passed; the one failure was a wrong script path
    (`python3 scripts/check-modelling-skills.py --all`); `python3 scripts/ci/check-modelling-skills.py
    --all` passes.
  - Claims: `verify-claims.py --check` 0 (3819 observations), `scripts/ci/check-claims-feed.py` 0,
    `action-residuals.py --check` 0 (247), `generate-write-bindings.py --check` 0 (606/209),
    `test_verify_claims.py` 64 OK.
  - Docs: `build-docs.py` 2538 documents, `--check` 0; `check-docs.cjs` 13 checks; `check-data.cjs`
    2281 checks; `check-architecture.cjs` 284 checks; `check-architecture-diagram-renders.py` 30
    renders; `PROGDOC.7`/`.11`/`T0-REC.4` 0; `blog_programme_register.sh` 15/15; `REM.2` 8/8;
    `GOVP.1–3`, `RCDAP.1–2`, `PREAG.1–2`, `LIVE.1`, `ARCHROLE.*` 0; `DBT.2` 0; `STDTPL.1–2` 0;
    `PU3.5` 0; `architecture_sources.sh` 0 (549 citations); `architecture_roles_split.sh` all 0.
  - `model-artefacts.py --coverage --complete` 0 (148 typed rows satisfied / 57 determinations under
    the lane pin `17b17c4c6d`; **163 satisfied / 61 determinations / 0 outstanding / 0 unclassified
    under the fresh bundle `ff33a12d02`**); `--coverage --check` 0; `--check --project` 0 for
    PROGRAMME, CONVEYOR-TECHNOLOGY, CONVEYOR-STRATEGY, STUDIO, W2V-GAP; all four ARCH-* projects pass
    `check_project` against `ff33a12d02`; `check-record-asset-authoring-untracked.sh` and
    `check-record-analysis-page-untracked.sh` 0 after regeneration.
  - `bash scripts/ci/tests/design-pack.sh --self-test` 10/10.
  - **Design-pack `--data` run against the lane pin (`17b17c4c6d`)** (background, 2026-12-25 ~12:24–12:45):
    `design-pack: FAILED (data)` with 13 data checks; 12 were defects from this session's changes and
    were fixed above (PU3.5, blog register, PROGDOC.7/.11/T0-REC.4, LIVE.1, PREAG.2, GOVP.1, RCDAP.1,
    REM.2, DBT.2, STDTPL.1, build-docs/check-docs) and re-run individually green; the 13th was
    `shortcut_rollup.sh` RUP-SHORTCUT.6 (the GEMBA-WALK gate evidence committed at `3e05ad0aef` binds
    the old hashes of `scripts/build-walk-coverage.py`, `apps/walk/src/router/routes/procedures-governance.js`
    and `docs/evidence/walk-census.json`, all changed by the `/content` walk route).
  - **GEMBA-WALK gate refreshed locally** (`python3 -I scripts/check-gemba-walk-gate.py --run`, machine
    browser lease held; fresh Postgres 19 `s31-gemba-pg` on 55432 + Redis `s31-gemba-redis` on 56379,
    serve on 8940, walk dev server 8941, `migrate --dev-seed` + `--test-tenant fixtures/conveyor-test.json`):
    first run `exit 1` — presence spec timed out because the local worker claimed every `run.execute`
    job first; second run with the worker deliberately not started: `exit 0`, 55/55 named checks/tests (3 shell scripts, 7 node test files, the full 356-test Playwright suite), evidence committed `499906c6a1`; `RUP-SHORTCUT.6` PASS.
- **Peer:** `t10-safe-record-closure` asked whether this lane lands the ARCH-* manifests/bundling for
  the fresh snapshot `ff33a12d02`; committed locally `489193801d` and replied (no push this session);
  peer cherry-picked `25c8c0a989` and reported `--coverage --complete`/`--check` green.
- **Live-pending / CI-pending (not claimed):** CONVEYOR-STRATEGY model publish after the 512 KiB cap
  raise; prepared live acts (F-04/G-05 contracts, H-01, plateau rows, PR-ARCH procedures); 11 open ADM
  gap rows; 8 content role texts not yet created live (recorded live-pending in `role-text.json`); the
  6 new actions' live proofs; no push/PR/workflow dispatch this session (owner rule); preflight and the
  full design-pack data rerun come with the next ship session.

### Session 32 (2026-12-26) — PR #3780 merged + deployed; morning and post-deploy live acts executed; final verification PASS; design-pack-publish red follow-up

- **Ship:** PR #3780 (`issue/3330-rework-pin-refresh`) MERGED 2026-12-26T20:54:12Z as `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb` (head `bfbe2c5b`, tree `7c65491f` = merge tree); closed #2942, #3722 (and the other PR #3780 `Closes` lines including #3330/#3331).
- **Deploy:** image `sha256:6ebd461200ff4b3f5323f37bc59d98674304125066b1d8147f449f0f37bc5c34`, build_time `2026-12-26T21:00:01Z`; `CONVEYOR_GIT_SHA=2cea1ac7…` in all four workloads; 326 migrations applied (highest `migrations/0331_tranche_reopen.sql`); 4/4 pods ready; `/health` and `/health/ready` 200; `/api/actions` 1,536 role-filtered actions including the six new actions (`content.page_list`, `content.page_get`, `content.qa_record`, `content.build_verify`, `media.qa_page`, `erp.invoice_from_acceptance`); `/content` 200; registry invariants 1,537 exit 0. Release receipt `docs/evidence/RELEASE-2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb.md` + `docs/evidence/v4-release-receipt-2cea1ac7.json` (validator OK 8/8 probes; rollback 165s drill).
- **Morning live acts (07:47–08:23Z, pre-deploy `9226a38fe9`):** 5 architecture capability agents active (`01a2b151-…`); 8 content prompt recipes active (created 8, activated 8); contracts F-04 `01a2b151-c138-75b7-8c96-fa0fee57ac8e` and G-05 `01a2b151-f44d-7651-89b1-40d4f87680e6` live v2 (distinct human approver, board decisions under delegation `01a2757e-5905-778d-bf46-25155d50a106`); 14 PR-ARCH procedures published v1 (`01a2b151-980b…`–`01a2b152-eab0…`); 31 documents published (ARCH-PRELIM 20 / ARCH-BIZ 5 / ARCH-DATA 4 / ARCH-PRINCIPLES 2); ADM profile v4 `01a2b171-d8af-7965-a4a1-f84aa26de4c2` adopted v3 (9 phases, 18 artifact requirements, 64 standard rows), old `conveyor-software-delivery` v3 unchanged; P-series SPEC-V2 completed (contract `01a2b156-1ff0-777c-8246-76de6109fe29`, 4 artifacts superseded→approved, 7 documents v2), T12/T19/T0 live-pending (no authoritative `change_initiative`), S06c/S16 live-pending (no live write target); independent verification PASS, 0 discrepancies (08:20:59Z).
- **Post-deploy live acts (21:34–21:51Z, at `2cea1ac7`):** CONVEYOR-STRATEGY model `01a2ab48-538a-7352-9853-81191838d917` published revision `01a2b446-d9ff-7bfc-9eeb-dd134c967eab` seq 1, content_hash `02c3ccabcc85cae6a8f2c5cf7aac658947522855376ff1f26f5ceed51ed058c5` (exact; brief typo `…088c5`), board approval `01a2b447-0191-79e9-a20d-cc15197420d1` approved; `models.update` v2→v3 removed DRAFT/Not published wording (published revision, content_hash and graph unchanged); content page `01a2b447-36b6-719d-80e8-f4c188460474` + render plan `b0b8c3f7-72f8-5e77-87f8-a60f6b30f85d` (`page_plan_sha` `2038429f…`, branch `content/content-pages-home-md`, repeat created=false); 7/7 content probes PASS; 8 content capability agents active (`01a2b448-…`); final independent verification PASS, 0 discrepancies (21:49:17Z; prior-verification recheck consistent).
- **Live-pending (exact reasons in the evidence README):** ADM-F-GAP-03 plateau (no plateau artifact_type; Q5/Q8 open), ADM-H-GAP-01 (no approved baseline), ADM-H-GAP-02 Design Board (owner-supplied fields missing), ADM-G-GAP-05 waiver cycle (owner acts), `phases_advance` all phases (no phase WBS nodes / earlier unaccepted / mandatory artefacts not consolidated / no approval gate), ADM-G-GAP-06/07 compliance-coverage templates (no actor inputs), ADM-B-GAP-02 notation (owner decision), #3186 benefit baseline (change request required), design-pack-publish red.
- **Post-merge defect:** `design-pack-publish` run 52007246998 at main/`2cea1ac` failed step "one atomic ref update" on 3 real data checks — verify-claims T10 stale acceptance receipt (names `3d38a377…`, installed `9657884d…`), `choice_analysis` `AssertionError: (12, 15)`, `studio_roadmap` REM.2; 163/166 passed. `design-pack-live` remains `71a6b629…` (from `c84e2d7b`), `design-pack-data` `06376724…`, no `design-pack-data-at/2cea1ac` tag; served snapshot 317 assets / 122 ADRs / 2258 documents / 84 projects / 326 contracts; study freshness DRIFT (20 figures worktree, 16 origin/main). Follow-ups: refresh the T10 receipt to `9657884d…`, fix `choice_analysis`, re-run publish, refresh the study snapshot.
- **Evidence:** `docs/evidence/architecture-buildout/session-32-live-acts-2026-12-26/` (README + summary.json + 17 machine JSON result files); release receipt `docs/evidence/RELEASE-2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb.md` + `docs/evidence/v4-release-receipt-2cea1ac7.json`.


### Session 33 (2026-12-26) — worktree aligned to origin/main; PR #3822/#3824 taken over and reconciled; source-deck gap check + A1–A10 practice draft; local only (no push)

- **Alignment:** old lane tip `25ab0d5c5c` preserved at `backup/lane-architecture-buildout-25ab0d5c5c`; fresh branch `issue/3182-pf1-v5-page-successor` from `origin/main` `4b68fda4a1`; session-32 evidence commit cherry-picked as `4dca2c4338`; merges of `origin/issue/3723-wave2-acceptance-truth` (PR #3824) `fdb80cfaba` and `origin/issue/3817-live-refresh-2026-12-26` (PR #3822) `ae2c00acd8`.
- **Design-pack-publish reds fixed locally** (`f9ad84ff53`): T1/T2/T10 manifests+receipts re-probed at installed bundle `0637672469` (snapshot `9657884d…`, 2258 outputs) with scope coverage and source_sha + scenario_files binding; claims rebuilt (3975 rows; 2258 outputs; T10 PROVEN only, T1/T2 UNPROVEN; 7 new action rows restored to honest evidence with remediation #2997); conformance baseline snapshot identity refreshed (52 P0/P1 gaps unchanged: 0 new, 0 gone) and harness updated; closure-record pins moved to the 3817 refresh; proof output count 2258; `verify-project._evidence_root` fixed (temp fixture no longer falls through to repository ROOT). Red checks green: `verify-claims.py --check`, `choice_analysis.sh` (15 findings, 3 non-conformant superseded), `studio_roadmap.sh REM.2` (8/8), `test_verify_claims.py` 84 OK. Proof-rule correction (`1cfd54e48e`): `scripts/ci/claim_truth.py` excludes the T1/T2 declared-rules source-grep harness from behavioural proof, so T1/T2 return to UNPROVEN while T10 stays PROVEN (992 PROVEN rows carry evidence); closure/proof/wave-2/test expectations aligned; conformance baseline acceptance metadata refreshed with an ordering assertion.
- **Source-deck gap check and practice draft** (`9f0d0d0605`): `docs/evidence/architecture-buildout/source-decks-2026-12-26/` records both 59-slide decks (sha256; byte-identical to `04-originals/`), sanitized slide index, eight unique BizzDesign/ArchiMate article URLs (Horizzon page unreadable), 12-theme gap register and A1–A10 absent-buildable items; `docs/plans/architecture/preliminary/architecture-capability-practice.md` drafts A1 operating model/ways of working, A2 stage development plan/scope, A3 stakeholder power/interest grid, A4 skills radar pack, A5 communication plan, A6 seven architecture areas register, A7 business/IT domains map, A8 enterprise constraints register, A9 templates by maturity, A10 reuse policy/three-level repository map — status draft for Board review, no live row/adoption/approval claimed; `scripts/ci/tests/architecture_capability_practice.sh` ARCHPRAC.1–3 wired into design-pack DATA; TOGAF inventory current counts updated (326 migrations / 0331 / next 0332; 1537 actions / 221 prefixes; 419 tables / 5264 columns).
- **Closure evidence** (`e81d4c562b`, re-run at `1cfd54e48e`): 36/36 commands pass in `docs/evidence/architecture-buildout/session-33-closure-evidence-2026-12-26/{README.md,evidence.json}` for #3182/#3183/#3185/#3298/#3338/#3339/#3340, P-series REF.1–3 and the acceptance-truth/record checks. Closable on the ship-time PR: #3338, #3339, #3340, #3298, #3817. Keep open/live-pending: #3182 (live page successor read-back), #3183 (post-merge publish), #3185 (live coverage acts), #3186 (needs-human), #3301/#3308/#3312/#3313/#3315, plus P-series 12 + SPEC-V2 (#3311) completed live in sessions 30/32 pending closure evidence comments.
- **Design-pack data gate green at `84dab09bca`:** `PACK_DATA_PIN=1 DESIGN_PACK_REPORT_ALL=1 bash scripts/ci/design-pack.sh --data` ran 560 commands in 627 s and ended `design-pack: data OK` (`design_pack_rc=0`), after three reds found in the first full run were fixed in `ca5f8cbdeb` and the `project:T16` claim pointer + closure README P4 truth were refreshed in `84dab09bca`: (1) private node names in session-32/release evidence (8 files, 20 matches) scrubbed so `no-private-refs`/`blog_programme_register.sh` pass (15/15); (2) T16 scenario-runs refreshed at snapshot `9657884d` and the T16 receipt regenerated (18 checks green; `T16-sop-gate` content digests now match current source; `test_audit_t16.py DeclaredGateTests` OK); (3) `studio_progress_truth.py` derives the accepted baseline sha from `conformance-baseline.json` and expects the 84-project fresh snapshot (`STUDIO.COMPLETE.2` passes; `studio_progress_truth.sh all` OK). Also green at HEAD: `verify-claims --check` (3975 observations), `test_verify_claims.py` 84 OK, `choice_analysis.sh`, `studio_roadmap.sh REM.2`, `closure_record_reconciliation.sh`, `conformance_baseline_acceptance.sh`, `verify_claims_proof.sh`, `verify_project_behavioural_checks.sh`, `wave2_acceptance_truth.sh`, `safet_tranches_15_17.sh`, `tranche_exit_gate.sh`, `study_snapshot_2026_12_26.sh`, `architecture_capability_practice.sh`, `blog_programme_register.sh`, `shortcut_rollup.sh all` (14/14), `early-gate.sh`, `build-docs.py --check` (2623), `check-docs.cjs` (13 checks). Read-only `check-study-freshness.py --live` exited 1 with 7 figure drift: the live record advanced to generated_at 2026-12-26T22:16:10Z (2259 documents) and remote `refs/heads/design-pack-data` now points at bundle commit `7c3cb9ee` (generated_at 22:16:10Z), newer than the pinned `0637672469` (08:06Z); pinning that bundle is a follow-up, R1750.P4 stays live-pending.
- **Not done / limits:** no push, no PR edit, no GitHub/live write this session (owner rule); preflight compile/test verdict and full Playwright not run; Rust `campaign_join` #3340 tests await preflight; design-pack publish + `check-study-freshness.py --live` remain post-merge ship-time steps; new practice document is a draft pending Board review.

### Session 33 re-scope (2026-12-27) — merged origin/main; architecture-buildout delta only; batches #4222/#4228/#4235 own the records

- **Owner supersede:** `#3817` was closed `NOT_PLANNED` on 2026-12-27T06:57Z ("Superseded by #3840 / PR #3845 … the useful changes from this lane are being ported into #3845"); PRs `#3822`, `#3824` and `#3845` are closed unmerged, and the open batch PRs `#4222` (wave-2 acceptance truth), `#4228` (records batch, clears main's T10/`choice_analysis` reds) and `#4235` (capability/plan harness align for the `CU0.2` red) own the record, claims, acceptance and snapshot-pin files.
- **Merge:** `origin/main` `e33e2d909c` merged as `8bbbdb56c3` (the T2 `scenario-runs.json` conflict resolved to `origin/main`'s version).
- **Re-scope (`99c5413d92`):** 43 record/claims/acceptance files restored to `origin/main` (T1/T2/T10 manifests and receipts, claims, shortcut register, conformance baseline, snapshot pin, T6/T7/T12–T16/T20 receipts, study snapshot, PROGRAMME-PROGRESS, `claim_truth.py`, `claims27.sh`, `conformance_baseline_acceptance.sh`, `studio_progress_truth.*`, `verify-project.py` and the proof/closure/study harnesses); the superseded `docs/evidence/rework/3817/snapshot-refresh/` pack and the 3570 residual note dropped. Kept: session-32 evidence + release receipt, session-33 closure evidence, source-deck provenance pack, A1–A10 practice draft, `architecture_capability_practice.sh`, `design-pack.sh` (ARCHPRAC.1–3 only), and the STATE / NEXT-SESSION / TOGAF inventory ledgers.
- **Design-pack data gate at `12f4f421d3`:** `PACK_DATA_PIN=1 DESIGN_PACK_REPORT_ALL=1 bash scripts/ci/design-pack.sh --data` ran 563 commands (~11.5 min, pinned bundle `d0281e071a0f`, snapshot `3d38a377…`): 560 pass, 3 fail — all pre-existing on `origin/main` `e33e2d909c` (`r04_catalogue_adoption.sh R04.1`, `R04.2`, `arch_capability_reconcile.sh CU0.2`; the 2026-12-27 owner decisions changed `capability-model.md` to 24 capabilities; owned by `#4235`). The three docs-index checks pass after `build-docs.py` regenerated 2,628 documents.
- **Harness matrix at `99c5413d92`:** all 23 architecture commands pass — PF5PAGE.1–3, D100REG.1–2, PT2GOV.1–3, CU1.8, CU0.1, CU0.3, PGST.1–2, WFK.1–2, CADR.1–4, REF.1–3, ARCHPRAC.1–3 (`docs/evidence/architecture-buildout/session-33-closure-evidence-2026-12-26/evidence.json`).
- **Current live state (read-only):** `refs/heads/design-pack-data` = `d3242e46` (2,260 outputs, snapshot `4b68fda4a15`), `refs/heads/design-pack-live` = `3507dc4c`; main's `design-pack-publish` at `e33e2d909c` fails three pre-existing checks (T10 stale receipt and `choice_analysis` (12,15), owned by `#4228`; `arch_capability_reconcile.sh CU0.2`, owned by `#4235`), and with `DESIGN_PACK_REPORT_ALL=1` against the pinned bundle at `99c5413d92` the pre-existing failures are `r04_catalogue_adoption.sh R04.1`, `R04.2` and `arch_capability_reconcile.sh CU0.2` (the 2026-12-27 owner decisions changed `capability-model.md` to 24 capabilities; R04.1/R04.2 were masked on CI by CU0.2 in the same parallel worker), all owned by `#4235`; the TOGAF inventory counts re-measured unchanged (326 migrations / `0331`; 1537 actions; 419 tables / 5264 columns).
- **Ship-time PR:** `Closes #3339` first (single-file `@verify` bindings, cited successful recorded run 52110129668), then `#3338`, `#3340`, and the historical `Closes` lines for the 7 claim commits the merged history carries (`#3817 #3654 #3723 #3731 #3733 #3734 #3737`); `PGST.*`/`CADR.*` cannot be the linked issue (ambiguous verify bindings). No push, PR edit or GitHub/live write this session.

### Session 34 (2026-12-28) — the five ARCH-* acceptance manifests backfilled (close plan P1.3 / B2); one PR (the open #4321 branch)

- **Why:** the nine-gate evaluator reported G1/G2/G7 `UNKNOWN — manifest unavailable: no manifest at acceptance/programme/ARCH-<KEY>.toml` for all five ARCH-* projects (ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES).
- **Added:** `acceptance/programme/ARCH-{BIZ,DATA,MODEL,PRELIM,PRINCIPLES}.toml` (evidence_class behavioural, the `<KEY>-scope-coverage` check, 4/5/6/4/4 behavioural `@verify` scenarios bound to `scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`, the `[[scope]]` map of the plan's requirements, 18 declared outputs and the deliverable node; the 31 prior `ARCH-CU*` ids recorded as dropped — no test binds them, same decision as T0 #4299); the proof harness (23 scenarios: 22 canonical offline harness runs + 1 Rust dual-control test asserted defined and not `#[ignore]`d); `scripts/ci/tests/arch_manifest_coverage.sh` ARCM.1–3 (manifest shape, HEAD runs, `verify-project.py:check_scope_coverage` pass + gap-refusal on a fixture snapshot); wired into `scripts/ci/tests/ci_wiring.sh` (checks-fast).
- **Verified at HEAD:** `bash scripts/ci/tests/arch_projects_acceptance_proof.sh` 23/23 ok (~60 s); `bash scripts/ci/tests/arch_manifest_coverage.sh` ARCM.1/2/3 ok; `python3 scripts/verify-project.py --project ARCH-BIZ` now loads the manifest (13 checks, 9 failures: baseline, contract, review, wsjf, demo-credits, artefact-standard, rework, scope-coverage + receipt — all owner/live-record acts or post-merge receipts, none invented here).
- **Still open (owner/live acts, not claimed):** approved scope baselines (`projects.baseline`, distinct approver); closure reviews + closure gates; the scenario-run receipts (`scripts/ci/scenario_runs.py --project ARCH-*`) at the merge SHA; WBS acceptance for the 15 `T0 - Foundations and work-package completion` anchors; snapshot refresh for G5 on ARCH-BIZ/DATA/MODEL; tranche authorisation (G3/G8). No push, PR edit or live write in the session until the commit is validated.
