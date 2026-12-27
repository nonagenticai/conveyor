# Architecture buildout — next-session plan (long-lift lane)

**Tracking issue:** #3176 · **Prepared:** 2026-12-20 · **Baseline:** `origin/main` `6ab2aa739b`

**Owner direction (2026-12-20):** prepare the next session's work and capture it in GitHub issues and a
long-lived shared local worktree. The remaining buildout is done locally on a shared lane and results in
**only 1 PR when the work is actually mostly done**; use PRs only for **major work items**. After wave 1
the path is the **preliminary follow-ups (#3152–#3157)** before the **C-U9 / C-U4 model chain**. The TOGAF
architecture capability is the most important part of the conveyor, followed by MSP and SAFe.

> **State 2026-12-27 (session 33, re-scoped; `docs/plans/architecture-buildout/STATE.md` is the source of truth):**
> The owner closed `#3817` as superseded by `#3840` / PR `#3845` (ported into the records batch
> `#4228`) and opened the batch PRs `#4222` (wave-2 acceptance truth), `#4228` (records batch,
> design-pack-publish reds) and `#4235` (capability/plan harness align for the CU0.2 red). Branch
> `issue/3182-pf1-v5-page-successor` merged `origin/main` `e33e2d909c` (`8bbbdb56c3`) and was
> re-scoped (`99c5413d92`) to the architecture-buildout delta only: 43 record/claims/acceptance
> files restored to `origin/main`; the superseded `#3817` refresh evidence and the proof-rule
> `claim_truth.py` change dropped. Kept (33 files): session-32 live-acts evidence + the `2cea1ac7`
> release receipt; session-33 closure evidence; the 2026-12-26 source-deck provenance pack, gap
> register and A1–A10 practice draft (`docs/plans/architecture/preliminary/architecture-capability-practice.md`,
> status draft, Board review pending) with `ARCHPRAC.1–3` wired into design-pack DATA; STATE /
> NEXT-SESSION / TOGAF inventory ledgers (326 migrations / 0331; 1537 actions; 419 tables / 5264
> columns re-measured). Architecture harness matrix at the re-scoped HEAD: all 23 commands pass
> (PF5PAGE.1–3, D100REG.1–2, PT2GOV.1–3, CU1.8, CU0.1, CU0.3, PGST.1–2, WFK.1–2, CADR.1–4,
> REF.1–3, ARCHPRAC). Live `refs/heads/design-pack-data` is `d3242e46` (2,260 outputs, snapshot
> `4b68fda4a15`); main's remaining design-pack-publish reds are `#4228` (T10 stale receipt,
> `choice_analysis`) and `#4235` (`CU0.2`). No push, PR edit or GitHub/live write this session.
> Evidence: `docs/evidence/architecture-buildout/session-33-closure-evidence-2026-12-26/`.

## Session 33 next steps (ship time, 2026-12-27)

1. **Ship the re-scoped branch as one PR** from `issue/3182-pf1-v5-page-successor`: body in
   `/tmp/s33-pr-body-v3.md` (linked issue `#3339` — the only one of the three closable units
   whose `@verify` ids bind a single test file and can fall back to a cited successful recorded
   run; `PGST.*` and `CADR.*` each bind three/two files and would be refused `ambiguous verify
   id` as the linked issue). `Closes #3339 #3338 #3340` plus the historical `Closes` lines for the
   7 claim commits the merged history carries (`#3817 #3654 #3723 #3731 #3733 #3734 #3737`), as
   batch PR `#4222` declares them.
2. **Merge-time gates:** preflight compile/lint; after `#4222`/`#4228`/`#4235` land (the branch is
   disjoint from their files) the design-pack-publish run should go green; verify
   `check-study-freshness.py --live` at the deployed SHA.
3. **Close `#3338`, `#3339`, `#3340`** with the PR's `Closes` lines; keep `#3182`/`#3183`/`#3185`/
   `#3186` and the live-pending P-series refactors open with the reasons in the pack.
4. **Board review** for the draft `architecture-capability-practice.md` (status draft; owner
   programme-architect; reviewer Board; review_date 2027-01-15); ADM-H-GAP-02 Design Board and
   ADM-F-GAP-03 plateau remain live-pending.

## Session 32 next steps (2026-12-26) — superseded locally by session 33

The three next steps below were executed locally in session 33; the design-pack red fixes were
re-scoped back to `origin/main` on 2026-12-27 and are owned by the batches `#4222`/`#4228`/`#4235`
(publish and study-freshness live run remain ship-time after merge).

1. **Resolve the design-pack-publish red at `2cea1ac7` and re-run the publish.**
   - Run 52007246998 failed step "one atomic ref update, never a pull request" (163/166 checks
     passed, 3 failed):
     - `python3 -I scripts/verify-claims.py --check` → `claims: FAIL project:T10: PROVEN project
       receipt is not proof: the acceptance receipt is stale: it names snapshot
       3d38a377cf71c0afb8c06846e83e67f083e7143f, the installed snapshot
       9657884d89bd6a1acd5ec9a572afd4d056f942e8` — refresh the T10 acceptance receipt to the
       installed snapshot `9657884d…` (do not edit the gate to accept the stale receipt).
     - `bash scripts/ci/tests/choice_analysis.sh` → `AssertionError: (12, 15)`.
     - `bash scripts/ci/tests/studio_roadmap.sh REM.2` → `7 passed, 1 failed` (REM.2 requires the
       claim ledger to pass verify-claims).
   - State while red: `design-pack-live` = `71a6b6299d0ac8ea48bdb2c7f5a57d0f7040b24b` (`from
     c84e2d7b4edbf5a24890da7dba40a37901246a61`), `design-pack-data` =
     `063767246987903d73630c34479132585f5d4c1e`, no `refs/tags/design-pack-data-at/2cea1ac…` tag;
     live bundle 317 governed assets / 122 ADR rows (expected 315 / 121), 2227 documents / 83
     projects / 321 contracts; staging bundle 2258 documents / 84 projects / 326 contracts.
   - Re-run `design-pack-publish`, then **refresh the study snapshot** evidence:
     `check-study-freshness.py --live` exit 1 DRIFT — 20 figures vs `study-snapshot-2026-12-24`
     (worktree `e0e8c653`) and 16 figures vs `study-snapshot-2026-12-26` (origin/main `4b68fda4`);
     live 2258 documents / 317 governed assets / 326 contracts / 84 projects vs evidence
     2227/315/321/83 (origin/main) and 2220/315/319/82 (worktree). Evidence:
     `s32-deploy-publish.json`.
2. **Phase-advance prerequisites (live-pending, exact reasons).** `architecture.phases_advance` is
   refused for every phase: no ADM phase WBS nodes exist on any ARCH-* project (ARCH-PRELIM 8,
   ARCH-BIZ 9, ARCH-DATA 7, ARCH-MODEL 10, ARCH-PRINCIPLES 5; all milestone/work_package;
   `materialise_adm_phases_tx` only via projects create/update/programme_meta/pm.charter/pm.plan);
   every earlier phase node must be accepted; each (project, phase) needs an approved
   `architecture.phases_advance` approval gate (none exists); each phase's mandatory approved
   artefacts must be on the same project (`principles_catalog` is not approved on any project; f
   `implementation_migration_plan` is on ARCH-BIZ while the F-04 delivery_contract is on
   ARCH-PRELIM; g needs live delivery_contract + compliance review + statement_of_intent on one
   project and no compliance review exists). Other live-pending items: ADM-F-GAP-03 plateau (no
   plateau `artifact_type`; Board Q5/Q8 open), ADM-H-GAP-01 `changes.request` (no approved
   baseline on ARCH-PRELIM), ADM-H-GAP-02 Design Board (owner-supplied
   `commissioning_authority`/`members`/`decision_limits` missing; board_decide refuses a stub),
   ADM-G-GAP-05 waiver cycle (owner acts; no live waiver; deviation review needs chosen contract,
   distinct reviewer, level/findings/evidence, owner_user_id, reason, impacts, future
   reassessment_at), ADM-G-GAP-06/07 compliance-coverage templates (102 live contracts without a
   compliance review at plan read), ADM-B-GAP-02 notation (optional; owner decision).
3. **P-series authoritative metadata gaps (`#3312 T0`, `#3315 T19`, `#3313 T12`).** All three are
   live-pending because `change_initiative` has no authoritative source (nothing written; no
   metadata invented): T12 also lacks `purpose`, `stakeholders`, `scope` (empty/`[]`); T0 and T19
   have committed stakeholder sources (`docs/evidence/rework/tranche-0/rework-content-T0.json`,
   `tranche-4/rework-content-T19.json`) but not `change_initiative`; T19's second artifact and 9
   document updates were skipped; draft successors remain draft (reviewer_id null, no approval
   references). T0/T19 contracts are live v2; T12 contract none. An authoritative
   `change_initiative` source or owner decision is needed before re-running. `#3301 S06c` and
   `#3308 S16` remain live-pending: no live reviewed-record target carries the retired citation
   (stale citation is only in committed local rework-batch snapshots, targeting T0 SoAW contract
   `01a1ff45-b2ce-7276-8a88-cf3d744e7976`, handled by #3312). SPEC-V2 (`#3311`) is completed.
4. **Content workbench delivery/QA next acts.** The content page exists live: document
   `01a2b447-36b6-719d-80e8-f4c188460474` (`Conveyor — one Rust application`, `site.page_spec/2`,
   route `/`, `content/pages/home.md`, 5 blocks) with render plan `b0b8c3f7-72f8-5e77-87f8-a60f6b30f85d`
   (`page_plan_sha` `2038429f3497f9391f2dd3bac24fa8ca09599b02b824d9e735d79c0df1570132`, branch
   `content/content-pages-home-md`, files `content/index.json` + `content/pages/home.md`,
   idempotent). Live readback: `review_status: draft`, `delivery: null`, `qa_artifacts: []`,
   `pr_link: null`. Next acts: run `content.qa_record` browser QA over the page path/viewport
   matrix, `content.build_verify` on a configured profile, delivery to the repo PR/branch, and
   review approval; 8 content capability agents are active (`01a2b448-…`) and 7/7 action probes
   passed. Note `site.inventory` is still unmapped without domains (baseline).
5. **#3186 benefit baseline (B10 / BL-04).** Profile `01a27f47-4899-7328-aeee-80f416ff1699` is
   draft v5 with placeholder baseline 0.0; `benefits.baseline` was refused 409
   `benefit_change_required` and has no change_id input — an approved change request is required
   before setting a real baseline; two baseline measurement rows exist (`01a29799-d353-7d2c-96d8-914977a11519`,
   `01a27f96-e359-7e51-98be-0c698af557b1`); no value/target/profile/approval invented.
6. **No waived items.** No live waiver exists (`architecture.waivers_list` items `[]`); no
   compliance-waiver or deviation was waived in session 32 and none is to be assumed. Do not
   invent owner/reviewer/waiver inputs; collect the owner/Board inputs named in item 2 first.

## Scope boundary — the standard's own evolution

conveyor implements the ADM, Architecture Board and governance for the enterprise's own
architecture records; it deliberately does not govern the TOGAF standard's own evolution (The Open
Group Architecture Forum, how TOGAF's own artefacts change). That absence is expected scope, not a
gap: the artefacts are there; the framework's governance is missing. Do not open a unit or issue
for the standard's own evolution.

> "If you expect TOGAF's governance — that the framework controls how its own artefacts evolve —
> you will find the ADM structure in conveyor, but no mechanism for the standard's own evolution.
> The artefacts are there; the framework's governance is missing."

## Lane

| Field | Value |
|---|---|
| Branch | `lane/architecture-buildout` (origin `origin/main` `6ab2aa739b` at capture; pushed claim marker `f70a444c07`; PR #3780 merged as `2cea1ac75e6bca9f9ba63aee55cea3b52e50bddb`; `origin/main` `4b68fda4a1` at session-32 measurement; local worktree HEAD `e0e8c653d3` — sync before next work) |
| Worktree | `.worktrees/architecture-buildout` (under the conveyor repo) |
| Tracking issue | #3176 |
| Local hook libs | `.githooks/{lib-prepush-remote.sh,lib-rust-gate.sh,lib-secret-scan.sh,prepush-remote-runner.sh}` are gitignored symlinks to `<repo>/.git/hooks/…` (same pattern as `.worktrees/issue-3146-pf1-v5-principles/.githooks/`). Recreate them if the worktree is re-created. |

**One PR per major work item, not per issue.** Slices commit locally on `lane/architecture-buildout`.
When a major work item is mostly done, push its lane HEAD to an `issue/<lead-n>-<slug>` ref and open
**one** non-draft PR from it with `Closes #<lead>` plus one `Closes #<each absorbed issue>` line.
This is the `issue-pickup` skill's *Adoption* rule for an issue that predates its branch (`lane/*`):
record `lane/architecture-buildout` in the issue's `## Claim` block, and at ship time push HEAD to
`issue/N-<slug>` and open the PR from that. See also `~/.claude/plans/LANE-WORKFLOW.md`.

## Where things stand (measured 2026-12-20)

**Wave 1 — historical (merged into the lane 2026-12-21); do not touch other worktrees/branches:**

| Issue | Unit | Branch (HEAD at capture) | Notes |
|---|---|---|---|
| #3146 | P-U1 | `issue/3146-pf1-v5-principles` (`4fdbde0986`) | PF-1 v5 re-authored as **`AP-01…AP-33`** (20 core + 13 data; old ids crosswalked); repo-wide re-key + `check-principles.py`; **absorbs #3158 (P-U2)** |
| #3147 | C-U1 | `issue/3147-capability-domains` (`2d3525234a`) | migration **`0232_capability_domain_vocabulary.sql`**; DB-truth 21-capability catalogue through capability actions; no seed import; `capabilities.portfolio` |
| #3148 | C-U2 | `issue/3148-trace-ends-meta` (`bad2137bb0`) | migration **`0233_trace_link_meta.sql`**; `trace_link` END_TYPES 10→18 **and trace meta column** |
| #3149 | C-U3 | `issue/3149-model-artefacts` (`962a0d638d`) | model-backed ADM artefacts, phase-gate staleness, Board `subject_kind='model'` |

- **PR #3123** (`Closes #3100`, head `issue/3100-archimate-architecture-docs` `f5acc36508`) is
  **MERGED** (2026-12-20T08:45:43Z, historical note above): the package docs
  (`docs/conveyor-strategy-architecture-2026-12-19/…`) are on main.
- **Merged preliminary deliverables on main:** #3112, #3113, #3114, #3118 closed; docs at
  `docs/plans/architecture/preliminary/`.
- No wave-1 PR is open yet. Other sessions' work not to touch: #3122, #3130, #3044, #3171, #3105,
  #3059, #3060, #3166, #3174.

## Stage 1 — preliminary follow-ups first (#3152–#3157), then ready T9 follow-ups

One row = one major work item = one PR. Preconditions are ordering/overlap constraints.

| Order | WP | Issues | Preconditions / overlaps |
|---|---|---|---|
| 1 | **WP-1 Artefact unit & governance baseline** | #3152, #3153 | **#3152 after #3149** (both edit `crates/store/src/architecture.rs`). #3153 after **#3148** (`crates/store/src/trace_link.rs`) and **#3146** (`docs/plans/procedures/architecture-and-pm-procedures.md`). #3153 also touches `architecture.rs:assert_phase_g_tx`, `crates/actions/src/architecture.rs`; live Design Board/procedure/waiver acts use the governed review/owner path — never invent membership/authority. |
| 2 | **WP-2 Preliminary practice & agent layer** | #3154, #3155, #3156 | #3154 after #3149 + WP-1 (`crates/actions/src/architecture.rs`, `crates/store/src/architecture.rs`, `crates/api/tests/architecture_capability.rs`); check migration and/or new `architecture.*` action (regenerate design pack). #3155 after #3146/#3153 (procedures doc) + human review gate for procedure publication. #3156 adds 5 `.claude/skills/` and edits `seed/role-agents.json`, `seed/organisation.json`, `seed/role-dispositions.json`, `seed/agent-grants.json`; `scripts/check-skills.py --check` needs a `CLAUDE.md` § Roles row per skill (rule file, owner-applied — R-08). |
| 3 | **WP-3 ADM coverage & OUT edges** | #3157, #3119 | Needs PR #3123 merged. **#3119 before C-U9 (#3151)**. #3157 must not duplicate #3119's edges; Phase E COA reconciliation aligns with #3151's `COA-01…07`. #3157 also reads/edits `crates/store/src/architecture.rs` → after #3149/WP-1. |
| 4 | **WP-4 Strategy content & profile** | #3115, #3116, #3121 | Needs PR #3123 merged. #3115 edits `crates/domain/src/profile/archimate.rs` (also #3111; #3162 reads profile kinds) → before #3111/#3162. #3116/#3121 author content artefacts/views. |
| 5 | **WP-5 DB truth & compliance re-key** | #3117, #3120 | **#3117 re-scope before pickup** (see constraints). #3120 after #3146; its acceptance opens GitHub issues from written reports — coordinate, do not duplicate open units. |
| 6 | **WP-6 Programme ADM gate application** | #3137 | After #3149 and WP-1 (#3153 touches `assert_phase_g_tx`). Touches `crates/store/src/architecture.rs` (`adopt_profile_tx`, `materialise_adm_phases_tx`, `advance_phase_tx`, `assert_phase_g_tx`), `crates/store/src/snapshot.rs:phase_progress`, `crates/actions/src/board/projects.rs`, `crates/actions/src/pm/mod.rs`, `crates/actions/src/architecture.rs`. Coordinate #3130 and #3161; 4 open questions with defaults (confirm at pickup). |

Ready but separate: **#3067** (T9 closure ownership unit for 4 P1 findings) — normal single-unit
protocol, not part of the model chain. **#3158 (P-U2)** is open/blocked but **absorbed by #3146** —
do not branch on it; re-scope/close after #3146 merges.

## Stage 2 — blocked model chain (each canonical unit = major work item = one PR)

| Order | WP | Issue | Unit | Blocked-by (merge first) | Notes at pickup |
|---|---|---|---|---|---|
| 7 | WP-7 | #3150 | C-U0 | #3146 | Capability reconciliation docs, SPEC §8.2/D79, framework map re-point. Shares SPEC/architecture docs with #3146/#3117. |
| 8 | WP-8 | #3151 (+ #3111) | C-U9 | #3147, #3148, #3149, #3146 + #3119 content first | Publish programme Motivation/Strategy model core. **Read `AP-01…AP-20` as `AP-01…AP-33`**. #3111 BA1.1–BA1.2 slices (Business layer, roles/RACI, 3 `artifact_type` rows via new migration, views) span WP-8/WP-14; no live publish before C-U9/C-U6. |
| 9 | WP-9 | #3159 | C-U4 | #3148, #3147, #3151 | Join-anchor migration renumbered to `0239` (body said `0226`); next free migration is now `0243`; strict `campaign.create`, `campaign.get|list`; file-sequenced with C-U1 on `migrate.rs`, `data-entities.json`, `data-architecture.md`. |
| 10 | WP-10 | #3160 | C-U5 | #3148, #3159 | `benefits.trace` read + `benefit_link` text-ref resolution; no schema. |
| 11 | WP-11 | #3161 | P-U3 | #3146 (via absorbed #3158) | Derivation/realization refresh, phase-gate refusal, evidence truth. **Read `AP-01…AP-20` as `AP-01…AP-33`**. |
| 12 | WP-12 | #3162 | C-U7 | #3148, #3159, #3160 | `strategy-architect` skill, viewpoints, allowlist tests; coordinate `.claude/skills/` + role arrays + `CLAUDE.md` row (owner-applied) with #3156, profile kinds with #3115. |
| 13 | WP-13 | #3163 | C-U8 | #3149, #3159, #3160 | Console "Motivation & Strategy" tab, benefit rail, Playwright (`apps/web/e2e/motivation-strategy.spec.ts`). |
| 14 | WP-14 | #3164 (+ #3111 leftover) | C-U6 | #3151, #3160, #3162, #3159, #3148, #3149, #3147, #3146 | Bind model to campaigns/benefits/strategy sets, live authoring, committed mirror, binding check. Last code unit of the chain. |
| 15 | WP-15 | #3165 | DU4 | #3150, #3147, #3159 + one full release after C-U1/C-U4 | Drop `business_capability`; migration **renumber** (body says `0228`); canonical owner of the `0228` drop (not #3117); confirm one release passed at pickup or stay blocked. |

### Issue → work-package map

| WP | Issues |
|---|---|
| WP-1 | #3152, #3153 |
| WP-2 | #3154, #3155, #3156 |
| WP-3 | #3157, #3119 |
| WP-4 | #3115, #3116, #3121 |
| WP-5 | #3117, #3120 |
| WP-6 | #3137 |
| WP-7 | #3150 |
| WP-8 | #3151, #3111 (BA1.1–BA1.2) |
| WP-9 | #3159 |
| WP-10 | #3160 |
| WP-11 | #3161 |
| WP-12 | #3162 |
| WP-13 | #3163 |
| WP-14 | #3164, #3111 (remaining) |
| WP-15 | #3165 |
| — | #3067 (separate closure unit); #3158 (absorbed by #3146); #3146–#3149 (wave 1, merged into lane 2026-12-21) |

## Verify / gate commands per issue

Each issue's acceptance harness is to create at delivery; the scenario ids are:

| Issue | Verify command |
|---|---|
| #3152 | `bash scripts/ci/tests/artefact_metadata_enforcement.sh METAENF.1` / `METAENF.2` |
| #3153 | `bash scripts/ci/tests/governance_followup.sh GOVP.1` / `GOVP.2` / `GOVP.3` |
| #3154 | `bash scripts/ci/tests/maturity_skills_hardening.sh MSH.1` / `MSH.2` |
| #3155 | `bash scripts/ci/tests/rcda_procedure_publication.sh RCDAP.1` / `RCDAP.2` |
| #3156 | `bash scripts/ci/tests/preliminary_agent_roles.sh PREAG.1` / `PREAG.2` |
| #3157 | `bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1` / `ADMC.2` / `ADMC.3` |
| #3111 | `bash scripts/ci/tests/business_layer_extension.sh BA1.1` / `BA1.2` / `BA1.3` |
| #3115 | `bash scripts/ci/tests/plateau_profile_extension.sh PLAT.1` / `PLAT.2` |
| #3116 | `bash scripts/ci/tests/table_c_artefacts.sh TABC.1`…`TABC.4` |
| #3117 | `bash scripts/ci/tests/db_not_seed_refactor.sh DBT.1`…`DBT.4` |
| #3119 | `bash scripts/ci/tests/out_catalogue_edges.sh OUTG.1`…`OUTG.3` |
| #3120 | `bash scripts/ci/tests/p_series_refactor_reports.sh REF.1` / `REF.2` / `REF.3` |
| #3121 | `bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1`…`KPI.3` |
| #3137 | `bash scripts/ci/tests/t9_adm_phase_gate.sh ADMP1.1`…`ADMP3.2` (8 scenarios) |
| #3150 | `bash scripts/ci/tests/arch_capability_reconcile.sh CU0.1`…`CU0.5` |
| #3151 | `bash scripts/ci/tests/arch_programme_model_core.sh CU9.1`…`CU9.3` |
| #3159 | `bash scripts/ci/tests/arch_strategy_join.sh CU4.1`…`CU4.8` |
| #3160 | `bash scripts/ci/tests/arch_benefits_trace.sh CU5.1`…`CU5.5` |
| #3161 | `bash scripts/ci/tests/arch_principles_derivation.sh PU3.1`…`PU3.7` |
| #3162 | `bash scripts/ci/tests/arch_strategy_architect.sh CU7.1`…`CU7.4` |
| #3163 | `apps/web/e2e/motivation-strategy.spec.ts::CU8.1`…`CU8.4` (Playwright) |
| #3164 | `bash scripts/ci/tests/arch_programme_model_bindings.sh CU6.1`…`CU6.9` |
| #3165 | `bash scripts/ci/tests/arch_drop_business_capability.sh DU4.1`…`DU4.3` |
| #3067 | `bash scripts/ci/tests/closure_t9_board_contracts.sh` (`CLOWN.T9.1`…`4`) |

Common gates (local; never a local Rust compile):

```bash
bash scripts/ci/early-gate.sh            # ~2–3 s offline static gate (also pre-commit hook)
bash scripts/ci/push-check.sh            # offline unfinished-commit gate (run before every push)
bash scripts/ci/gate-affected.sh         # diff-scoped pre-PR gate; GATE_AFFECTED_REMOTE=m1 for remote gate host
# Rust compile/lint verdict: push to issue/**|lane/**|slice/** runs preflight.yml (free compile loop)
bash scripts/ci/design-pack.sh           # when actions/entities change (actions.json, served-spec.lock.json, parity)
```

## Constraints / conflicts / stale text found at capture

1. **Wave-1 file overlaps** — wait for the wave-1 PR before editing: `crates/store/src/architecture.rs`
   (#3149; also #3152/#3153/#3154/#3157/#3137); `crates/actions/src/architecture.rs` (#3149; also
   #3153/#3154/#3137); `crates/store/src/trace_link.rs` (#3148; also #3153/#3155);
   `docs/plans/procedures/architecture-and-pm-procedures.md` (#3146; also #3153/#3155);
   `crates/store/src/migrate.rs`, `docs/design/architecture/data-entities.json`,
   `docs/design/architecture/data-architecture.md` (#3147, #3148; also #3159);
   `docs/plans/architecture/preliminary/preliminary-phase-assessment.md` (#3146).
2. **#3152 after #3149** (explicit): shared artefact approval/create code.
3. **#3158 absorbed by #3146** — do not claim; re-scope/close after #3146 merges.
4. **Stale `AP-01…AP-20`**: #3151/#3161 predate the 2026-12-20 full redo; #3146 publishes
   **`AP-01…AP-33`** (20 core + 13 data, DP folded, old ids crosswalked).
5. **Stale migration ids** (historical at capture; updated 2026-12-25: latest `0291_sales_acceptance_invoice_bridge.sql`, next
   free `0291` — `migrations/README.md`): main ended `0231`; wave 1 took `0232` (#3147), `0233` (#3148). Bodies naming `0226` (#3159), `0227` (#3147 old body), `0228` (#3165/#3117) renumber at
   pickup; check `migrations/README.md`, `crates/store/src/migrate.rs`, `scripts/check-migration-ledger.py`.
6. **#3117 overlaps wave 1 + #3165**: DBT.1 → #3147; DBT.3 → #3148; DBT.4 → #3146/#3147; DBT.2 →
   #3165. Re-scope #3117; do not run parallel with #3165.
7. **#3111 is `status:ready` but must wait for C-U9/C-U6**; it adds a migration (3 `artifact_type`
   rows) and roles/RACI (overlaps #3156 seed files; `seed_standard_tx` overlaps #3152/#3153/#3157).
8. **Seed/skills**: #3156 overlaps #3111 and #3162; `scripts/check-skills.py --check` requires a
   `CLAUDE.md` § Roles row per installed skill (owner-applied, R-08; #3162 Q1 default: no wait).
9. **Package docs on PR #3123 only** until it merges.
10. **#3119 before #3151** (owner 2026-12-19 GAP-06/GAP-08; #3151 Q1 default says no blocking edge —
    treat as sequencing precondition).
11. **Live acts/human steps**: #3153, #3155, #3137 include live acts; never invent approval/owner/
    membership — prepare evidence and use the owner/board path.
12. **Open questions with defaults** (confirm at pickup): #3137 Q1–4; #3159 Q1 (approved strategy-set
    rule); #3160 Q1 (all linked paths deterministic, unresolved in `unlinked[]`); #3161 Q1–2;
    #3162 Q1 (CLAUDE.md owner-applied, no wait); #3163 Q1–2 (new tab on `/design/adm`; programme
    workspace rail only); #3164 Q1–2; #3165 Q1–2 (confirm one release; DU4 canonical for `0228`).
    #3146–#3149 open questions were resolved 2026-12-20. #3152–#3157 have empty Open questions.
13. **No local cargo compile** — `preflight.yml` is the compile verdict. **Signed commits only**
    (`~/.claude/scripts/commit-with-retry.sh "<msg>"` or `git commit --signoff`); **never
    `--no-verify`**; **no force-push**; **no draft PRs / CI probing**; one bounded wait only;
    **do not touch** wave-1 worktrees/branches, PR #3123, or other sessions' branches (#3122, #3130,
    #3044, #3171, #3105, #3059, #3060).

## Protocol on the lane

1. Re-read tracking issue #3176 and this file. `git fetch origin`; confirm the chosen work item's
   blockers are merged (`gh issue view <n> --json state,labels`); if a `status:blocked` issue's
   blockers have all closed, `python3 scripts/ci/board.py --repo nonagenticai/conveyor` (or wait for
   the hourly board) releases its label.
2. At slice start, claim the issues in the chosen work item: add `status:claimed`, remove
   `status:ready`, post a claim comment naming `lane/architecture-buildout` and the lane HEAD, and
   write the issue's `## Claim` block (branch `lane/architecture-buildout`, HEAD, session, updated,
   `Adopted-from: —`). Do this without creating per-issue branches (the lane is the work branch;
   `issue-pickup` *Adoption*).
3. Work in slices: edit, run the issue's `Verify:` harness and `bash scripts/ci/early-gate.sh`;
   `git add`; commit signed on the lane (`commit-with-retry.sh`); push the lane branch when a slice
   integrates (`bash scripts/ci/push-check.sh` first, then `git push origin lane/architecture-buildout`).
   Prefer additive, small commits; never merge `origin/main` on every slice — only when the lane is
   conflicted or a required context reds because base moved.
4. When a major work item is mostly done: run `bash scripts/ci/gate-affected.sh` at HEAD; push HEAD
   to `issue/<lead-n>-<slug>` (`git push origin HEAD:issue/<lead>-<slug>`); open **one** non-draft PR
   with the four delivery headings, `Closes #<lead>` and a `Closes #<n>` for every issue in the work
   item, and the DoD results at the PR head. Do not open per-issue PRs; do not push/draft to probe CI.
5. Never commit in the shared root checkout; never touch the wave-1 or other sessions' worktrees.
