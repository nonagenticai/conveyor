# Architecture buildout — next-session plan (long-lift lane)

**Tracking issue:** #3176 · **Prepared:** 2026-12-20 · **Baseline:** `origin/main` `6ab2aa739b`

**Owner direction (2026-12-20):** prepare the next session's work and capture it in GitHub issues and a
long-lived shared local worktree. The remaining buildout is done locally on a shared lane and results in
**only 1 PR when the work is actually mostly done**; use PRs only for **major work items**. After wave 1
the path is the **preliminary follow-ups (#3152–#3157)** before the **C-U9 / C-U4 model chain**. The TOGAF
architecture capability is the most important part of the conveyor, followed by MSP and SAFe.

> **State 2026-12-24 (session 29, measured; `docs/plans/architecture-buildout/STATE.md` is the source of truth):**
> `origin/main` merged four times this session: `978677c5ee` (#3569 `install-design-pack-data`
> accepts the published full-pack pin tag; #3554 `produce.demo_film`) in `dca4841e2e`, then
> `49c8d0da1f` (#3579 portal-admin platform routes; #3558 tenant-services slot-sync migration
> `0272_slot_sync_secret_trigger.sql`) in `bc1645d175`, then `c2142093fc` (#3547/#3556 Bevy walk
> game; #3561/#3575 PR body contract — template `Verify` column, story closing line, body-edit
> trigger, `pr_body_check.sh`) in `93ab8e983c`, then `266bb7ac39` (#3574 cadence evidence query
> guard; #3578 queue-alarm sweep gate; #3570 wave-2 closure residuals — T7 PROVEN, RECON.14) in
> `e2a1232b7e` with `20d13dfc9f` making RECON.14 follow the active 2026-12-24 study snapshot;
> main's `0267`–`0272` keep their numbers,
> the lane block is `0280`–`0289` (**278** migration files, highest `0289_produce_qc_result.sql`,
> vector pin 289, next free **0286**; renumber alignment `e71b1e2bef` over 137 files).
> Data architecture 370 tables / 4612 columns / 28 core / 13 contexts / 1753 glossary terms /
> 357 force-RLS. **1412 actions** / 221 families; `served-spec.lock.json` 1469 operations (check
> 0 on the merged binary `/tmp/s29-conveyor`); walk census 88 routes; claims ledger **3807 rows**
> (3121 PROVEN, 683 UNPROVEN, 2 HONEST-EMPTY, 1 MISSING — T7 PROVEN after main's #3570), 311
> residuals; proof 44 sources /
> 177 scenarios (2 proved, 174 extraction-wall, 1 spec-mismatch, 0 contradicted; `contracts.json`
> regenerated for the 16 edited AS docs).
> **PR #3449 gate-deadlock fixes (owner-approved, in-lane):** tracked pin
> `docs/evidence/design-pack/pin.json` (`design-pack-pin/v1`, bundle
> `472a5de788f219bd330c2f09bc829bb02a6f560f` = the 121-row live-seed bundle) read by
> `resolve-design-pack-data.sh`; it applies only when the pinned commit is reachable from a
> staging candidate ref (`refs/remotes/origin/design-pack-data` or local
> `refs/heads/design-pack-data`), otherwise it warns and falls back to the base-tag walk
> (self-expiring override; malformed pin exits 1). DoR tranche rule: a `review_missing` flag is
> resolved when `authorisation_review_id` names a `continue` review of the tranche or its
> previous tranche (`assert_project_tranche_authorised_tx` shape) — issue #3067 / tranche 17
> now passes `pr_contract.py` locally on the 121-row snapshot. Ignored-tests registry 35/28/7;
> T16/T2/T4 gate evidence re-recorded; study evidence re-measured to
> `docs/evidence/study-snapshot-2026-12-24/` (2,215 documents, **315 governed assets**).
> **Architecture hygiene + GTM leftovers (local only):** orphan TOGAF harnesses (META/TI/STD)
> and CONTENT WP2/WP4 wired into design-pack DATA; gap-inventory/pins/prose refreshed;
> CLAUDE.md uml-modeller row (8 diagram families / 25 element kinds); `sales.m3` procedure
> template seeded (29 procedures); invoice disposition recorded (designed, not built — owner
> decision pending); doc truth fixes.
> **Validated locally at the ledger HEAD (no GitHub writes):** fmt 0; workspace clippy 0 at the
> merged trees (9m46s at `93ab8e983c`; 14m19s at `20d13dfc9f`, incl. shared-target lock wait);
> validator-deep PASS, its finding fixed in `d540423ae9` (exact store tranche
> mirror + negative fixtures); `ci_wiring.sh` once timed out under host load (main's PFAFF 12 s
> budget) and passes alone;
> 282 migrations + seeds on fresh PG19; proof/claims/ADM/package/data-architecture/model/
> coverage/study/register harnesses green on the pinned 121-row snapshot; `design-pack.sh --data`
> 525/528 with the 3 failures only the stale docs index after a ledger edit (rebuilt and re-checked
> green below); T16/T2/T4 re-recorded;
> targeted integration tests 68 passed / 1 environment-only failure on m4
> (`demo_film_ffmpeg::real_ffmpeg_demo_film_burn_in_and_custom_loudness`: homebrew ffmpeg 9.1
> has no libass `subtitles` filter; main's #3554 test, lane untouched); full Playwright not
> re-run (0 `apps/web` changes since the session-28 full-suite tree). Full evidence in `STATE.md`
> session-29 entry.
> **Next (pushing session — not done here; no GitHub writes this session):** (1) operator pushes
> the pinned bundle commit `472a5de788f219bd330c2f09bc829bb02a6f560f` to
> `refs/heads/design-pack-data` (force-with-lease; runbook
> `docs/evidence/architecture-buildout/adr-0042-seed/prepared-live-act.md` §4b — the newest base
> tag `design-pack-data-at/ac2f0305aa` → bundle `a19769362f` (and `c2142093fc` → `a538e79a73`) still carries 119 ADR rows with no
> adr-0042, so the staging push is required); (2) FF-push
> `lane/architecture-buildout` HEAD → `origin/issue/3151-architecture-model-chain` (clears
> CONFLICTING); (3) apply the prepared PR #3449 body `/tmp/s29-pr-3449-body-update.md`
> (`pr_contract.py` validated at the head); (4) preflight/web-gate/checks verdict, then merge;
> (5) after merge dispatch `design-pack-publish` with `data_ref=refs/heads/design-pack-data`
> (§4c) and run `python3 scripts/ci/check-study-freshness.py --live`; the published pack then
> carries 121 ADR rows (governed assets 315) and the pin override can be removed in a follow-up.
> 20 ADM rows, model/procedure publication, Board acts and other live acts remain live-pending.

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
| Branch | `lane/architecture-buildout` (origin `origin/main` `6ab2aa739b`; pushed claim marker `f70a444c07`) |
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
5. **Stale migration ids** (historical at capture; updated 2026-12-22: `0242` is the latest on the lane, next
   free is `0243`): main ended `0231`; wave 1 took `0232` (#3147), `0233` (#3148). Bodies naming `0226` (#3159), `0227` (#3147 old body), `0228` (#3165/#3117) renumber at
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
