# Architecture buildout — shared-lane state ledger

**Lane:** `lane/architecture-buildout` · **Worktree:**
`/Users/georgedekker/Movies/nonagenticai/conveyor/.worktrees/architecture-buildout`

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
| #3154 | `099a219409` | `architecture.assessments_remove` (destructive, approval-gated, duplicate-group check; mirrors regenerated to 1198 actions), `maturity_plan` behavioural tests, prepared dated target plan, migration `0236_skill_assessment_links.sql` (composite `job_catalogue` FK NOT VALID, `owner_role` default `architect`), `skills_assess` validation, `maturity_skills_hardening.sh` MSH.1/MSH.2 |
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

## Queue

| WP | Issues | Status | Notes |
|---|---|---|---|
| WP-1 | #3153 (with #3152 done) | **done locally** (`bb8637bf92`, `3879ceccca`, `92eb8b972e`, `65b24756a3`) | see log above; live acts pending owner |
| WP-2 | #3154, #3155 (#3156 done) | **done locally** (`099a219409`, `8a68d20315`, `efb56a9d1d`) | see log above; live clauses pending owner |
| WP-3 | #3157 (#3119 done) | **done locally** (`b304db96a1`, `2d2c394271`) | see log above; live rows/approvals pending owner |
| WP-5 | #3117 re-scope, #3120 re-key | **next** | `compliance-officer` + `general-purpose` (`bdd-delivery`); prepare mapping locally, do **not** open GitHub issues |
| WP-4 | #3115/#3116/#3121 verification | baseline PASS | re-run after later merges if touched |
| WP-6 | #3137 | pending | live acts prepared only |
| WP-7…WP-15 | #3150, #3151(+#3111), #3159, #3160, #3161, #3162, #3163, #3164(+#3111), #3165 | pending | model chain, order per `NEXT-SESSION.md` |
| P3 | #3182, #3183, #3185, #3067; #3184/#3186 needs-human | pending | GAP-01…GAP-14 folded into WP-3/WP-8, source-grounded only |
| M-A | tenant A strategy + brand content (merqi M8) | pending | local content + harness; live authoring + person approval are owner acts |
| M-B | acceptance receipts M8/M4/W1/BLOG/M5A–C/M5V/C1; missing M4 verify docs | pending | evidence only; mark live-pending truthfully |
| M-C | Wave D D1–D3, D5–D6 | pending | D2 blocked by other worktrees' blog fixes; live runs wait for bridge + approval |

**Do not touch:** other sessions' worktrees/branches — blog fixes #3248, #3250, #3273, #3274,
#3275; #2441; #2417.

## Session handoff (2026-12-21, session 2)

- **DONE (local commits only):** WP-3 `b304db96a1`, `2d2c394271` (#3157 — ADM phase D/E/H/A
  coverage, COA reconciliation, ADM-PHASES.md + ADM-PHASE-ARTEFACTS.json + ADMC.1–3 harness;
  `validator-deep` PASS-WITH-FINDINGS, all 7 findings fixed in `2d2c394271`). Baseline WP-4
  harnesses re-run green (PLAT.1–2, TABC.1–4, KPI.1–3, OUTG.1–3).
- **NEXT (this lane):** WP-5 — #3117 re-scope (DBT.1→#3147, DBT.3→#3148, DBT.4→#3146/#3147,
  DBT.2→#3165); #3120 compliance re-key — prepare mapping locally, do **not** open GitHub issues.
  Harnesses `db_not_seed_refactor.sh` DBT.1–4; `p_series_refactor_reports.sh` REF.1–2.
- **NOT THIS LANE:** blog fixes #3248, #3250, #3273, #3274, #3275 (own worktrees); #2441, #2417;
  #3184/#3186 human signatures; #3067 separate closure unit.
- **BLOCKED / PENDING APPROVAL:** push + `preflight.yml` compile verdict; `served-spec.lock.json`
  refresh (needs built binary/CI artifact; covers WP-1 `views.rs` description, WP-2 new action and
  output fields); walk-census freeze; PR creation; GitHub claim labels/comments; #3120 opening
  issues; #3183 live seed; tenant-A live authoring/approval; Wave D live runs; live clauses of
  WP-1/WP-2 (Design Board open/convene, procedure publication PR-ARCH-11…14 and PR-ARCH-09/10,
  waiver/SoI live receipts, dated target plan recorded, tenant runway backlog read-back).
