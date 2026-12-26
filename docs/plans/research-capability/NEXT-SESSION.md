# Research capability — next session (long-lift lane)

## Session handoff (2026-12-25, session 12 — audit-test backfill + deep validation to PR-ready)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, local commits
only (no push, no PR, no GitHub mutation). `origin/main` merged six times this session:
`0501b79945`, `003ba7b132`, `40713a935b`, `e4cf308a0d`, `a783bcb4a6`, then `6d50b11f17`.
Main's migrations `0272`–`0279` are kept at main's numbers and the lane's own 19 migrations are
`0280`–`0298` (gate-affected check 3b refuses a branch that deletes an applied main migration);
next free `0299`. `docs/design/data/actions.json` holds **1392 actions** (main added
`prompt_recipes.update`); `served-spec.lock.json` holds **1458 operations**; the design-pack pin
is `17b17c4c` (2,220 outputs). **`origin/main` has since advanced to `b9b96f9849` (it moved
during the final gate run) and conflicts with HEAD; merge it in the next session and re-run the
gate.** Owner decisions for this session: write the audit-2..13 blind tests then deep-validate
everything; fix everything until green; re-record all three receipts.

**Landed commits (in order, this session):**
- `e5219cd365` merge origin/main `0501b79945` (no new migrations).
- `e8ac2ae2b6` R20-AUDIT test backfill + first compile fixes (see the R20-AUDIT section below).
- `78847e4575` store deep-validation fixes (migration restored output guard; grants; corpus-pin
  join; run_list use_mode; fixtures; clippy).
- `0fee7a9716` action deep-validation fixes (in-process dispatch of the 7 R20-H/J methods;
  counts; rights_check snapshot; raw-arm OR; source_capture; machine-principal test).
- `e1cd7ede1f`, `f556469429` served-spec lock regenerated (1448, then 1454 ops).
- `b6b239b0b9` T2 receipt (22/22); `c51bd6d3e6` GEMBA-WALK receipt (55/55);
  `f2ff288079` design-pack data truth; `2b96843834` merge `003ba7b132`;
  `cb47e0d255` post-merge claims/coverage/receipts; `e90da0e0b9` README/closure draft count;
  `2d832ebdef` merge `40713a935b`; `71dbdc2583` restore main's 0272/0273 + renumber;
  `b383bae49e` data-architecture register; `904ae3949d` merge `950a636b68`;
  `e3dc5c69c1` walk-game catalog 119 research actions.
- `0d13797aa0` merge origin/main `e4cf308a0d`: main's `0274`–`0277` kept, lane migrations
  renumbered, served-spec lock 1458 ops, claims/write-bindings regenerated.
- `e6b871d002` post-merge claims truth: 65 research/strategy write actions classified in
  `scripts/claims/write-bindings.json` (51 bound to their executed tests, 14 parity-only as
  residuals; 653 bindings + 160 residuals reproduce), `action-residuals.json` 222 named,
  `test_verify_claims` count updated; T2/GEMBA receipts re-recorded.
- `9ddb5554bb` merge origin/main `a783bcb4a6` (`screens.json` both sides kept).
- `9fe1a491dc` `apps/server/tests/snapshot_deterministic.rs` seed counts updated to the research
  seed (9 departments, 52 jobs, 31 releases).
- `b5aefd01d4` merge origin/main `2383de3ae9` (claims.json, T14 content digest,
  PROGRAMME-PROGRESS regenerated from the new pin).
- `e0cb673768` read-proof evidence objects restored on the 117 research/strategy ledger rows.
- `b57b5001f6` `crates/store/tests/test_tenant.rs` runtime catalogue counts (81 card-type
  families, 324 type processes).
- `caedac9beb` merge origin/main `6d50b11f17`: main's `0278`/`0279` kept, lane migrations
  renumbered to `0280`–`0298`, data-entities/architecture regenerated, migrate ledger 294.
- `b13e105430` T2 (22/22) and GEMBA-WALK (55/55) receipts re-recorded after the fourth merge.
- `e42301e8a9` walk-game research office station binding + room counts (73 rooms: 38 desks,
  18 boards, 9 councils, 8 racks; 382/382 walk-game tests green).

**Validated this session (local, deep):**
- Full `gate-affected.sh` at `e42301e8a9` (`/tmp/s12-gate-final6.log`): checks 1a(start), 3,
  3b, 1b design-pack data (227 commands), 5, 1d (walk coverage 90/1392, grounding 90), 0b, 1c
  (served-spec lock 1458 ops), 1 clippy `-D warnings` on the affected closure (35 crates), 2,
  2b nextest "all 129 attempt(s) passed" — **every check green**. The only refusal is check 1a
  (end): `origin/main` advanced to `b9b96f9849` while the 50-minute run was in flight and now
  conflicts with HEAD (it lists 29 paths). Re-fetch, merge and re-run the gate next session.
- Receipts: served-spec.lock.json 1458 ops `--check` OK; GEMBA-WALK `--run` exit 0, 55/55
  (shell 3/3, node 7/7, walk Playwright 340 passed/1 skipped) and `--check` OK; T2 `--run`/
  `--check` OK (22/22); T4 coach/T16 sop `--check` OK; T14 content-block refreshed and `--check`
  OK.
- Suites run earlier in the session: store `research_*` 157/157, `organisation` 16,
  `process_seed` 25; actions `research_*` 114/114, `estate_toolkits` 15, `t14_live_receipts` 9,
  `estate_toolkit_drafts` 2, `strategy_capability` 8, `registry` 54, `process_catalogue` 2,
  `work_package_gate_chain` 11, `parity_http_mcp` 4; walk-game 382/382; S3 wire 3/3 +
  `tool_job_storage` 1.
- Static gates green at HEAD: fmt, migration ledger 294, registry invariants 1392, data
  architecture 368 tables/4600 columns, agent wiring, claims `--check`,
  `test_verify_claims` 64/64, early-gate.

**What remains:** merge `origin/main` `b9b96f9849` (and any later tip), resolve the conflict
list from check 1a, re-run `gate-affected.sh`, then the single PR (owner-gated only).

**Environment notes (measured this session):**
- The shared `target/claude` is rebuilt by peer sessions; build, copy the binary privately and
  verify `--print-openapi | grep research.protocol_list` before running it. If the copied binary
  is killed with SIGKILL and the kernel log says `load code signature error 2`, run
  `codesign -f -s - <binary>` (ad-hoc re-sign) and retry.
- `scripts/ci/gate-affected.sh` takes ~50–85 min for this lane; `origin/main` moves hourly, so
  its check 1a (end) frequently refuses after a green run — the fix is a merge plus one more
  run. Check 2b needs `PATH` with the ffmpeg-full cell (`/opt/homebrew/Cellar/ffmpeg-full/9.1_1/bin`
  first — Homebrew `ffmpeg` lacks `drawtext`), `GATE_AFFECTED_REMOTE=`,
  `GATE_LOCAL_NEXTEST=1`, `NEXTEST_BIN=$HOME/.cargo/bin/cargo-nextest`. `cargo-guard` refused
  clippy once at 22 GiB free (30 GiB floor); `CARGO_GUARD_MIN_FREE_GB=10` completed the run.
- Port 8932 is needed by the GEMBA walk dev-server: check `lsof -iTCP:8932` first (another
  worktree's orphaned `apps/web/e2e/*-stub.mjs` held it once). Walk suite ran on a private
  stack: PG 55434, Redis 56380, signed binary on 8931, `WALK_API=http://127.0.0.1:8931`.
- The design-pack data bundle must be materialised from the current pin
  (`fetch-design-pack.sh` + `install-design-pack-pin.sh` + `build-design-pack.sh --no-fetch`)
  after a merge that changes the pin; `verify-project.py` needs CONVEYOR_SSH_KEY, so gate
  receipts are re-recorded with the gate scripts' `--run` and the T14 content block is refreshed
  from `check-t14-toolkit-gate.py --binding`.

---

## Session handoff (2026-12-24, session 11 — R20 closed: G/H/I/J/K/M/N/O, audit-14 test, static-only)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, clean tree,
local commits only (no push, no PR, no GitHub mutation — owner static-only working mode).
`origin/main` merged early to `266bb7ac39` (`7a4c6765ef`); no new main migrations; lane
migrations are now `0272`–`0290`; next free `0291`.

**Commits this session (10):**
- `7a4c6765ef` merge origin/main `266bb7ac39` (claims.json union resolved: main's T6/T7 rows).
- `2a48a6baee` **R20-I** (S9) migration `0284_research_terminology_release_pin.sql`: optional
  `ConceptRef(system, release, code)` pin on both mapping sides (`from_system`, `from_release`,
  `to_system`, `to_release`) with completeness CHECKs and store validation; manifest entry
  carries the pin only when set (legacy hash unchanged); `mapping_diff_tx` + action
  `research.mapping_diff`.
- `237efb9024` **R20-O** (S15) migration `0285_research_proposal_bundle.sql`: `ProposalBundle`
  (classification, calibrated confidence, alternatives, validation issues) on extraction
  proposals and appraisal drafts; structural store validator +
  `research_profile::validate_proposal_bundle` against the profile's optional
  `proposal_bundle` schema; inputs/outputs extended.
- `0c3619fd99` **R20-M** (S13) migration `0286_research_field_provenance.sql`: append-only
  `research_field_provenance` (RFC 6901 pointer, presence/typed absence, completeness, evidence,
  locator); actions `research.provenance_set|provenance_get`.
- `6c9462ca6b` **R20-N** (S14) migration
  `0287_research_bitemporal.sql`: half-open `valid_from/valid_to/known_from/known_to` on
  claim/observation/guideline, `research_bitemporal.rs`, `*_list_as_of_tx` with `as_of` /
  `valid_at`, action inputs/outputs extended.
- `b99b8c95e2` **R20-G** (S7) migration `0288_research_object.sql`: `research_object` /
  `research_object_member` (one primary report, included-only, citation precondition store +
  trigger); `research_object.rs`; actions `research.object_create|object_add|object_get|object_list`.
- `181886233c` **R20-K** (S11) migration `0289_research_source_surveillance.sql`: `research_source.authority_level`
  (`unverified|declared|verified|primary`); packs `country-packs`, `field-packs` (catalogue 10);
  append-only `research_surveillance_check` + action `research.surveillance_check` (reports
  change, never auto-withdraws).
- `f32c6d252e` **R20-H + R20-J** (S8/S10) migration `0290_research_synthesis_survival_methods.sql`:
  `apps/scientific/src/stats.rs` REML/HK, prediction interval, Egger, PET-PEESE, raw-arm
  measures with zero-cell handling, WLS meta-regression, Kaplan–Meier/RMST, partitioned
  survival, EVPI/CEAC/CEAF; methods +7 (`meta_regression`, `raw_arm_meta`, `survival_fit`,
  `partitioned_survival`, `evpi`, `ceac`, `ceaf`), `meta_analysis` optional `estimator`;
  packs `evidence-synthesis` / `health-economics` updated; `ECONOMIC_MODEL_METHODS` 6→11.
- `ee0ffe9321` session-11 audit test — idempotent `research.source_capture` reuse
  (`crates/actions/tests/research_r20.rs`).

**R20 is closed:** all 18 `@verify` slices (R20.1–R20.18) implemented.

**Validated this session (static only — no compile, no tests, no browser):**
- `cargo fmt --all -- --check`; `scripts/ci/early-gate.sh`; migration ledger (290); registry
  invariants (1,391 actions); data architecture (368 tables, 4,599 columns); data governance;
  agent wiring; walk coverage `--check --game` (90 routes / 1,391 actions, 0 gaps); walk
  grounding routes; ui-parity; claims `--check`; action-residuals `--check`; T14 toolkit-gate
  `--check`; walk npm tests (ran after R20-I only).
- **Stale and recorded for deep validation:** `served-spec.lock.json` (1426 ops; missing the
  session-11 actions: `research.mapping_diff`, `research.provenance_get|provenance_set`,
  `research.object_add|object_create|object_get|object_list`,
  `research.surveillance_check`); GEMBA-WALK receipt; T2-gate receipt; all Rust tests written
  or changed this session (never compiled/run); clippy.

**Blind fixture/API changes for the deep-validation compile pass:**
- `NewResearchClaim`, `NewResearchObservation`, `NewResearchGuideline` gained
  `bitemporal: BitemporalInterval` (all 26 constructors in src/tests updated with `default()`).
- `NewResearchSource` gained `authority_level: Option<String>` (13 constructors updated with
  `None`).
- `NewExtractionProposal` / `NewAppraisalDraft` gained `bundle: ProposalBundle` (8 constructors
  in `research_tools.rs` updated with `default()`); outputs gained 4 bundle fields.
- `NewResearchMapping` / `ResearchMappingRow` / `ResearchMappingViewRow` / `MappingOut` gained
  `from_system/from_release/to_system/to_release`.
- Claim/observation/guideline rows and outputs gained `valid_from/valid_to/known_from/known_to`;
  `ObservationListIn`/`ClaimListIn`/`GuidelineGetIn` gained `as_of`/`valid_at`;
  `*_propose` / `guideline_register` gained the four interval inputs.
- `meta_analysis` output gained `estimator`, `tau2_reml`, `prediction_interval`.
- `RESEARCH_PACK_KEYS` 8→10; `ANALYSIS_METHODS` 15→22; `ECONOMIC_MODEL_METHODS` 6→11.
- New test modules registered in `crates/store/tests/all.rs` (`research_object`,
  `research_surveillance`) and `crates/actions/tests/all.rs` (`research_object`).
- New tests: `crates/store/tests/research_object.rs`, `research_surveillance.rs`,
  `research_protocol.rs` (release diff), `research_evidence.rs` (field provenance, bitemporal),
  `research_tools.rs` (bundle validator), `research_pack.rs` (packs);
  `crates/actions/tests/research_object.rs`, `research_mapping.rs` (R20.9),
  `research_profile_schema.rs` (bundle), `research_r20.rs` (provenance, bitemporal,
  surveillance, audit-14), `research_analysis_engines.rs` (meta_regression/HK, raw arms,
  survival, partitioned survival, EVPI/CEAC/CEAF).

**Audit-fix test backfill status:** session-10 list minus audit-14 is STILL QUEUED — audit-2
(pinned publication policy), audit-3 (unblinding seat union), audit-4 (`source_resolve` display
leak), audit-5 (output evidence collection + document source rights), audit-6/7 (human-only
unblind/adjudicate, unblinded visibility; needs an agent/service principal fixture), audit-8
(profile rights defaults on search_run/source_capture/import_create), audit-10..13 (race
serialisation + source_resolve advisory lock). PLAN.md § R20-AUDIT lists the behaviours.

**Deep-validation checklist (on owner request):**
1. `cargo-guard.py` check / `clippy -D warnings` (store, actions, server, web, walk-game,
   walk-world, apps/scientific, all targets).
2. Postgres 19 suites: the whole research store + action set, plus every new suite/assertion
   listed above; check the 0284–0290 CHECKs/triggers against fixtures (0287 interval defaults,
   0288 citation trigger on test fixtures inserting members, 0289 authority default, 0290
   method CHECK widening).
3. Rebuild the server binary; `served-spec-lock.sh --write`; walk-grounding `--actions
   --served`; GEMBA-WALK `--run`/`--check`; T2 gate `--run`/`--check`; `gate-affected.sh`.
4. The single PR remains owner-gated.

**Environment recipe:** unchanged from session 8 (Postgres 19 docker on 55432/55433, Redis 8
56379, RustFS, `cargo-guard build -p conveyor-server`, betterleaks 1.10.1 first on PATH for
commits).

---

## Session handoff (2026-12-24, session 10 — R20 kernel+trust slices A/C/D/P/Q/R, audit-fix tests, static-only)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, clean tree,
local commits only (no push, no PR, no GitHub mutation — owner static-only working mode).
`origin/main` merged early to `b71f1e51a3` (`3d89485f93`); main's new migration
`0272_slot_sync_secret_trigger.sql` renumbered to `0278` on this lane (migrations now
`0272`–`0283`; next free `0284`). Merge resolved `crates/store/src/migrate.rs` (ledger 278),
`docs/evidence/rework/T2-gate.json` (kept main's newer receipt; still stale, see below) and
`migrations/README.md` (reserved block recorded).

**Commits this session (8):**
- `3d89485f93` merge origin/main `b71f1e51a3` (migration renumber 0272→0278, ledger/grants).
- `2eb0624a3f` **R20-A** (S1) migration `0279_research_rights_grant.sql`: `USE_BASES` evaluator
  with territory/attribution/expiry/link_only (`denied|expired|territory|attribution_required|
  link_only|unknown_use_basis`), existing predicates delegate, new `provider_send`/
  `model_inference`/`translation` predicates, append-only `research_rights_grant` override
  layer (`grant_set_tx`/`grant_list_tx`/`grant_candidates_tx`/`apply_grants`/
  `evaluate_subject_use_tx`), actions `research.rights_set|rights_get|rights_check`;
  analysis-input, draft/document inference and capture store checks evaluate via the grant-
  aware entry point; tests `crates/store/tests/research_rights.rs`,
  `crates/actions/tests/research_rights.rs`.
- `913505d291` **R20-C** (S3) migration `0280_research_diagnostic_decision.sql`:
  `use_mode` (`exploratory|publication`, default exploratory, in the spec canonical hash) on
  spec/run, append-only `research_diagnostic_decision` (`unreviewed|accepted|rejected`,
  advisory-lock serialised, rejected terminal), action `research.analysis_decide` (human-only
  `403 diagnostic_requires_human`), `compile_check_tx`/`publish_check_tx` refuse exploratory/
  unreviewed/rejected runs; output/kernel test fixtures now seed publication runs with an
  accepted decision; tests in `research_analysis.rs` and `research_r20.rs`.
- `3dd041acc2` **R20-D** (S4) migration `0281_research_output_withdraw.sql`: `withdrawn|
  superseded`, `supersedes_id` (write-once)/`withdrawn_by`/`withdrawn_at`/`withdraw_reason`,
  rewritten `guard_research_output`, `output_withdraw_tx`/`output_supersede_tx`,
  `Withdrawn(state)` error (`409 output_withdrawn`), `canonical_counts`/`canonical_counts_hash`
  in artifact + manifest and verified (snapshot/artifact/manifest); actions
  `research.output_withdraw|output_supersede` (human-only); tests in `research_output.rs`,
  `research_r20.rs`.
- `9009af6b24` **R20-P** (S5/leftover) migration `0282_research_acceptance_gates.sql`: gates
  `research.extraction.accept` / `research.appraisal.judge` (human-only list + effect),
  append-only outcome rows `research_extraction_acceptance`/`research_appraisal_judgement`,
  seated authority `research.extraction_accept` / `research.appraisal_judge` (403
  `acceptance_authority_required`), seeded on the `data_extractor`/`appraiser` positions,
  actions `research.extraction_accept|appraisal_judge`, process YAML updated; tests
  `research_tools.rs`, `research_r20.rs`.
- `84ecdf5a2a` **R20-Q** (S6/leftover) migration `0283_research_verification_run.sql`:
  `contradictions_tx` (accepted supports/refutes pairs over one evidence row),
  `research_verification_run` (items validated, evidence ids deduped/sorted, hash-pinned
  `evidence_set_hash`), actions `research.contradictions|verification_run`; tests
  `research_r19.rs`, `research_r20.rs`.
- `46a9970583` **R20-R** (leftover) no migration: `research_hash_profile.rs` (profile id
  `conveyor.research.canonical_hash` v1, six conformance fixtures, `verify`, `hash_value`,
  `pin`), `hash_profile` pinned in analysis manifest, output manifest, output artifact and
  evidence-snapshot manifest; actions `research.hash_profile_get|hash_profile_verify`;
  `SCIENTIFIC-COMPAT.md` section; tests `research_hash_profile.rs`, `research_r20.rs`.
- `3dc28306e6` session-10 tests for session-9 audit fixes (partial, deterministic subset):
  stale protocol-lock approval refused (`research_r19.rs`), profile validators fail closed
  (`research_r19.rs`), 0277 DB gate guards for observation/claim acceptance
  (`research_r19.rs`), duplicate corpus member (`research_protocol.rs`), indirect observation
  analysis-input rights (`research_r20.rs`).

**Validated this session (static only — no compile, no tests, no browser):**
- `cargo fmt --all -- --check`; `scripts/ci/early-gate.sh`; migration ledger (279);
  registry invariants (1383 actions); data architecture (364 tables); data governance; agent
  wiring; walk coverage `--check --game` (90 routes / 1383 actions, 0 gaps); ui-parity; walk
  npm tests; claims `--check` (3772 rows); action-residuals `--check` (283 named); T14
  toolkit-gate `--check` — all green at HEAD.
- **Stale and recorded for deep validation:** `served-spec.lock.json` (1426 ops; 14 actions
  missing from the lock: `research.reliability_compute`, `research.locator_resolve`, and the 12
  added this session — walk-grounding `--actions --served` reports 14 orphan grants);
  GEMBA-WALK receipt (`a tested source file has changed since the recorded run`);
  T2-gate receipt (`a tested source file has changed since the recorded run`); all Rust tests
  written/changed this session (never compiled/run); clippy.

**R20 remaining (PLAN.md § R20, not started):** R20-G (S7 ResearchObject study grouping),
R20-H (S8 synthesis depth), R20-I (S9 terminology release pinning), R20-J (S10 survival and
economic models), R20-K (S11 country/field packs + surveillance), R20-M (S13 field-level
provenance + typed absence), R20-N (S14 bitemporal assertions), R20-O (S15 rich ProposalBundle).

**Deep-validation checklist (on owner request):**
1. `cargo-guard.py check` / `clippy -D warnings` (store, actions, server, web, walk-game,
   walk-world, all targets).
2. Postgres 19 suites: the whole research store + action set, plus this session's new tests
   (`research_rights` store/actions, `research_analysis`, `research_output` R20-C/D tests,
   `research_tools`, `research_r19` R20-Q + audit tests, `research_protocol` duplicate-member
   test, `research_hash_profile`, `research_r20` actions). Fixture updates made blind:
   `NewAnalysisSpec` gained `use_mode`; `ResearchAnalysisSpecRow`/`ResearchAnalysisRunRow`
   gained `use_mode`; `spec_canonical_hash` gained a `use_mode` argument; `ResearchOutputRow`
   gained `supersedes_id/withdrawn_by/withdrawn_at/withdraw_reason`; seeded publication runs
   in `research_output.rs`/`research_r16_kernel.rs` now also insert an accepted diagnostic
   decision; manifests/artifacts gained `hash_profile` (and outputs `counts`) so hard-coded
   manifest/artifact hashes may need refreshing.
3. **Still untested audit-fix behaviours** (write with the suite running): audit-2 pinned
   publication policy, audit-3 unblinding seat union, audit-4 source_resolve display leak,
   audit-6/7 human-only unblind/adjudicate + unblinded visibility, audit-8 profile rights
   defaults on search_run/source_capture/import_create, audit-10/11/12/13 race serialisation
   and source_resolve advisory lock, audit-14 idempotent source_capture reuse, audit-5 output
   evidence collection and document source rights, plus R20-B/E/F/L assertions already in the
   session-9 suites.
4. Rebuild the server binary; `served-spec-lock.sh --write`; walk-grounding `--actions
   --served`; GEMBA-WALK `--run`/`--check`; T2 gate `--run`/`--check`; `gate-affected.sh`.
5. The single PR remains owner-gated.

**Environment recipe:** unchanged from session 8 (Postgres 19 docker on 55432/55433, Redis 8
56379, RustFS, `cargo-guard build -p conveyor-server`, betterleaks 1.10.1 first on PATH for
commits).

---

## Session handoff (2026-12-24, session 9 — R20 source-delta register started, fresh audit fixes, static-only)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, clean tree,
local commits only (no push, no PR, no GitHub mutation — owner static-only working mode).
`origin/main` merged early to `978677c5ee` (`d315b71b2a`); no new main migrations.

**Commits this session (10):**
- `d315b71b2a` merge origin/main 978677c5ee (T14 receipt kept, PROGRAMME-PROGRESS regenerated).
- `81f2840e61` **R20-B** (S2) blinded screening aggregates — own-assignments-only queue while
  blinded, `stages` empty / counts withheld as zero with `blinded: true`, 404 for a seat filter
  the viewer does not hold.
- `998a8b43ce` **R20-L** (S12) inter-rater reliability — new `research_reliability` store
  module (agreement rate, Cohen's/Fleiss' kappa, ICC(1,1)), action
  `research.reliability_compute` (refused 409 `screening_blinded` until completion; appraisal
  drafts), walk screen read + destination table + e2e mock + action-map grant, catalog updated.
- `b4c67f143a` **R20-0** conformance doc truth from the fresh static audit (migration refs,
  Scope count, README tool table, appraisal frameworks, quarantine vocabulary, statement/R20-P
  notes).
- `0e61373639` **R20-E** (S5) typed EvidenceLocation selector union (`kind` union + legacy
  free-form accepted), `quoted_text_digest` pinned at capture, `research.locator_resolve`
  round-trip action, walk action entry + grant.
- `400e5d29ac` **R20-AUDIT** session-9 adversarial audit fixes (audit findings 1,2,3,4,6,7,8,
  10,11,12,13,14,16,17): stale protocol-lock approval refused; publication policy and sign-off
  authorities from the output's pinned profile version; unblinding seat set includes assigned
  seats; source_resolve display-rights leak closed; human-only screening unblind/adjudicate;
  unblinded decisions visible only to the unblinding member/seat (or after completion); pinned
  profile rights defaults in search_run/source_capture/import_create; protocol-version-row
  lock serialises decisions/unblind/adjudicate/completion/dedupe; advisory lock on
  source_resolve; idempotent source_capture evidence reuse; profile validators fail closed;
  duplicate corpus member refused.
- `fa5e2030ed` **R20-AUDIT-2** audit findings 5, 9, 15: analysis inputs resolve
  observation/claim/document rights transitively; output evidence collection includes
  observation/claim-referenced evidence; uncapped document evidence list; linked
  research-source rights checked before generated drafts; migration
  `0277_research_r20_gate_guards.sql` requires an approved gate row for observation/claim
  acceptance and output publication.
- `7eca520393` **R20-F** (S6) evidence-snapshot gates ledger — manifest records `protocol`,
  `corpus`, `gates_evaluated`, `gates`, `fully_gated`; assertions added to the store test.

**Validated this session (static only — no compile, no tests, no browser):**
- `cargo fmt --all -- --check`; `scripts/ci/early-gate.sh`; migration ledger (273);
  registry invariants (1371 actions); data architecture (359 tables); data governance; agent
  wiring; walk coverage --check --game (90 routes / 1371 actions, 0 gaps); ui-parity;
  walk npm tests; claims `--check` (3760 rows); action-residuals `--check`; T14 toolkit-gate
  `--check` (all green at HEAD).
- **Stale and recorded for deep validation:** `served-spec.lock.json` (1426 ops; missing
  `research.reliability_compute` and `research.locator_resolve` — walk-grounding `--actions
  --served` names them; needs a built binary); GEMBA-WALK receipt (content-bound; walk files
  changed — re-record needs wasm + Playwright); all Rust tests (new R20 tests written but
  never compiled/run); clippy.

**R20 remaining (PLAN.md § R20, not started):** R20-C (S3 analysis use_mode/diagnostic
decision), R20-D (S4 output withdraw/supersede + canonical counts), R20-G (S7 ResearchObject
study grouping), R20-H (S8 synthesis depth), R20-I (S9 terminology release pinning), R20-J
(S10 survival/EVPN/CEAC/CEAF), R20-K (S11 country/field packs + surveillance), R20-M (S13
field-level provenance + typed absence), R20-N (S14 bitemporal assertions), R20-O (S15 rich
ProposalBundle), R20-P (extraction/appraisal acceptance gates), R20-Q (contradiction/CoV),
R20-R (released canonical-hash profile).

**Deep-validation checklist (on owner request):**
1. `cargo-guard.py check` / `clippy -D warnings` (store, actions, server, web, walk-game,
   walk-world, all targets).
2. Postgres 19 suites: the whole research store + action set, plus the new tests
   (`crates/store/tests/research_evidence.rs`, `research_compat.rs`,
   `crates/store/src/research_reliability.rs` unit tests, `crates/actions/tests/research_r20.rs`).
   **Add tests for the R20-AUDIT fixes** (list in PLAN § R20-AUDIT) — they landed without a
   compile/test run; confirm the migration 0277 gate-guard triggers do not break existing
   superuser fixtures (they seed approved gate approvals; check every direct `UPDATE ... state
   = 'accepted'`/`status = 'published'` fixture).
3. Rebuild the server binary; `served-spec-lock.sh --write`; walk-grounding `--actions
   --served`; GEMBA-WALK `--run`/`--check`; `gate-affected.sh`.
4. The single PR remains owner-gated.

**Environment recipe:** unchanged from session 8 (Postgres 19 docker on 55432/55433, Redis 8
56379, RustFS, `cargo-guard build -p conveyor-server`, betterleaks 1.10.1 first on PATH for
commits).

---

## Session handoff (2026-12-24, session 8 — GEMBA unblock, fresh audit (both bases), R19, full local validation)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, clean tree, local
commits only (no push, no PR). `origin/main` merged four times this session, last to
`63ccb837e0`; lane migrations are now `0272`–`0276` (main took 0270/0271 for the tool-timeout
backfills).

**Commits this session:**
- `8f92dbceea` **R19 audit closure** (PLAN.md § R19): profile publication policy fails closed
  (R19-A1); `store:false` rights refused/quarantined `rights_denied` (R19-A2); migration 0276
  database lifecycle triggers on protocol/profile versions + frozen observation/claim settlement
  stamps (R19-A3); screening unblind seat/actor check + adjudication exclusion vocabulary
  (R19-A4); discovery year i64 range, repo_capture omitted_paths/truncated, source_capture empty
  locator precheck (R19-A5); doc-truth corrections for analysis_run/screen_score/source_capture/
  dedupe_cluster/manifest/vocabularies/engine names/migration refs; `research.output_export_list`
  seed grants; data-entities regenerated; source-delta register S1–S15 recorded in PLAN (not
  implemented — owner decision).
- `d02f4a1784` R19 store test fixture fixes.
- `b3694cf045` GEMBA-WALK receipt re-recorded (content-bound, 55/55 checks, exit 0).
- `3905c7861e`, `c613841b18`, `d1c11f26d5`, `f723c3f22a`, `247e91654b`, `c2df0f0620` merges of
  origin/main (renumbered migrations; erp published → 15 pub / 3 draft; conflict resolutions in
  estate_toolkits, STUDIO-SPEC, v2.js, claims.json, t14 catalogue, T14 receipt).
- `f25e1c40b3` programme dossier + architecture current-state census at 1369 actions
  (`research.*` 97, largest family).
- `c0a50ee8b1` design-pack data truth: research toolkit in v2.js/STUDIO-SPEC, 84 exists / 0 extend,
  1,369 actions, T14 toolkit-gate receipt re-recorded, undocumented `CONVEYOR_ADMIN_*` env rows in
  README.
- `daa974a477` trailing whitespace; `b7b6c54d4c` `#[allow(clippy::too_many_arguments)]` on server
  `migrate`; `8e4f260742` stray merge token removed from migrate.rs.

**Validated this session (local):**
- Compile `cargo-guard check -p conveyor-store -p conveyor-actions -p conveyor-server -p
  conveyor-web -p walk-game -p walk-world --all-targets` clean; clippy `-D warnings` clean on
  store/actions (all targets) and on the full affected closure (35 crates) when the tree compiles.
- Postgres 19 suites: store `research_r19` 5/5, store `research*` 130/130, `organisation` 16,
  `process_seed` 23, `r18_manifest` 1; actions `research_r19` 5/5, actions `research*` 89/89,
  `registry` 54 (1 ignored), `parity_http_mcp` 4/4 (alone, 300 s), `strategy_capability` 8,
  `estate_toolkits` 15, `process_catalogue` 2, `work_package_gate_chain` 11, `s3_wire` 3/3 with
  local RustFS.
- Walk: built `walk-world` wasm locally (rustup toolchain `1.100.0` PATH needed — Homebrew rust
  lacks wasm32; prebuilt wasm-bindgen 0.2.130 at `~/.local/share/wasm-bindgen-0.2.130/bin`,
  sha256 `b90ddb93…`), generated `apps/walk/pkg` (gitignored), full Playwright suite **341
  passed** including `world.spec.ts` `data-engine=ecs`; GEMBA `--run` + `--check` green.
- Static gates green at final HEAD: fmt, ledger 272, registry 1369, data architecture 359/4470,
  governance, agent wiring + self-test, walk coverage 90/1369 (0 gaps), grounding 0 unmapped /
  0 app-only, ui-parity, walk npm tests, early-gate, DPT all 30 checks, claims 3758, T14 gate
  check, GEMBA check.
- `gate-affected.sh` (local, `GATE_AFFECTED_REMOTE=`): checks 1, 1b (design-pack data), 1c
  (served-spec lock), 1d (walk coverage) pass. Check 2b (affected tests) is blocked only by host
  environment: (a) plain `cargo test` hits the documented cross-module provider leak (#1744) —
  run with `GATE_LOCAL_NEXTEST=1 NEXTEST_BIN=~/.cargo/bin/cargo-nextest`; (b) `s3_wire` needs
  `CONVEYOR_S3_ENDPOINT/ACCESS_KEY/SECRET_KEY/BUCKET` (local RustFS recipe in ci-public.yml);
  (c) `parity_http_mcp` (300 s alone) and `conveyor-media` Chrome test timed out/killed under
  parallel load when host disk was at 19–22 GiB free (below cargo-guard's 30 GiB floor; shared
  `target/claude` 192 GB — do not delete other sessions' artifacts). No lane code defect known.

**Still open:**
1. One clean `gate-affected.sh` run on a host with ≥30 GiB free (or CI), nextest + S3 env, at the
   then-current `origin/main`; no code change expected.
2. Source-delta register S1–S15 (PLAN.md § R19) awaits owner prioritisation (not in this lane).
3. The single PR remains owner-gated: push lane + open one non-draft PR only when the owner asks.

**Environment recipe (local validation):** Postgres 19 docker on 55432/55433 (`TEST_DATABASE_URL`),
Redis 8 on 56379, RustFS on any free port with bucket `conveyor-documents`, server binary from
`cargo-guard build -p conveyor-server`; `git commit` needs `~/.local/share/betterleaks-1.10.1/bin`
first on PATH; prepend rustup `1.100.0` toolchain bin for cargo/wasm; touch
`crates/proof-core/src/lib.rs crates/actions-derive/src/lib.rs` when the shared target reports
`unknown scope research:write`.

---

## Session handoff (2026-12-23, session 7 — queued validation + R18 gap closure + merge, local-only)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, clean tree, local
commits only (no push, no PR). Origin/main merged twice (to `f118b11c87`); lane migrations
renumbered to end at 0273. Session commits:
- `1bc5dfc939` **Phase-0 clippy + fixture fixes**: `unwrap_or` lint in `research_output.rs`;
  r17_profiles unused imports; r17_manifests `too_many_arguments`; three fixtures link evidence
  while the claim is proposed then accept (immutability trigger from session 6); the output
  tamper test simulates out-of-band drift with `session_replication_role = 'replica'`.
- `e654be28cb` **Phase-0 actions + lock**: write tools in `seed/toolkits/research.json` declare
  `idempotency = "required"` (publish contract); eight `invalid_value` assertions read
  `errors[0].code`; locked-protocol fixture carries its approval; `estate_toolkits` counts 18
  embedded manifests; `strategy_capability` counts 11 strategy actions;
  `served-spec.lock.json` regenerated (1406 ops); duplicate walk-action-map grants removed;
  1349 actions grounded.
- `68f012c58a` **R18** (PLAN.md § R18): R18-A manifest §4.6 completeness (environment, corpus,
  translation, evidence rights, real engine version, drift checks); R18-B source handling
  (source_resolve all-identifier dedupe, source_capture document path + persisted locators,
  repo_capture truncation reporting, resolver kinds in every profile); R18-C CS
  `research_engineering` department + 15 seats + cs role_mappings + cs activation; R18-D legal
  synthesis SOP mapping route, `research.output_export_list`, SCIENTIFIC-COMPAT alignment;
  R18-E web e2e route visits, walk grants/census at 1350 actions, served lock 1407 ops.
- `fca8806d01` **merge origin/main (1ce39fff6d)**: lane migrations renamed 0269–0272 then;
  migrate ledger combines main 0267–0268 + lane (renumbered); approval human-only gate list
  combines `dev.gate_set_set` with the research gates; process_seed runtime catalogue counts
  81 types / 324 processes / 4 maps; CS project RACI `A` in `research_engineering`;
  snapshot drift checks skip keys a pre-R18 manifest never had (empty `ManifestContext::default`
  carries the canonical empty translation frame); registry 1369 actions, data entities 359
  tables, walk census 90/1369, served lock 1426 ops.
- `6293916b60` **claims ledger**: one evidenced row per non-fixture lane action (95 rows,
  UNPROVEN, remediation `#2997`).
- `c8c270f239` **action residuals**: `action-residuals.json` regenerated — 277 named, exact and
  complete.
- `18c4c2bae2` **merge origin/main (f118b11c87)**: main's `0269_tool_timeout_bound_1500.sql`
  took 0269, so lane migrations are now `0270_research_terminology_mapping_metadata`,
  `0271_job_industry_key`, `0272_research_screening_conflict_reopen`,
  `0273_research_immutable_parent_delete` (ledger 269 migrations). T2 decision-ladder receipt
  re-recorded against the merged `approvals.rs` (now green); data entities/architecture and walk
  census re-frozen at 359 tables / 90 routes / 1369 actions.
- `dfcc1773d7` **walk search spec fix**: `getByRole("button", { name: "Search" })` became
  ambiguous once the lane's `Research` room button existed (substring match); three locators now
  pass `exact: true`.

**Validated this session (local):** compile `cargo-guard check -p conveyor-store
-p conveyor-actions --all-targets` clean; `clippy -D warnings` clean for both crates; Docker
Postgres 19 suites — store `research_` 121 passed (R18 tree), `r18_manifest`, `research_r17_profiles`,
`research_r17_manifests`, `research_org_template`, `research_compat`, `organisation` (92 seed
rows), `research_r16_seed`, `process_seed` (81 types / 324 processes / 4 maps); actions
`research_` (79→82 on merged tree), `research_r18` 3, `research_repo_capture` 3,
`research_r17_actions` 4, `research_compat` 8, `registry` 50→54, `parity_http_mcp` 4,
`strategy_capability` 8, `work_package_gate_chain` 11, `estate_toolkits` 15, `process_catalogue`
2. Static gates green at final HEAD: fmt, ledger 269, registry 1369, data architecture 359/4470,
governance, agent wiring, walk coverage 90/1369 (0 gaps), walk grounding routes 90/0 unmapped
and actions 1369 grounded (1036 scenario + 333 exclusion, 0 app-only), ui-parity, web coverage
1369, walk npm 85/85, early-gate. `served-spec.lock.json` regenerated on the merged tree from a
built server binary (1426 ops). Design-pack claims tests: 54 pass (with stale local ignored
`docs/design/docs/outputs.js` moved aside; that output is generated). Walk Playwright against a
fresh local stack (Postgres `conveyor_walk` migrated 269 + dev-seed + catalogue; server :8935
with CONVEYOR_DEV_AUTH; walk dev-server :8932): board spec 9/9, search spec 4/4, runs spec
passes alone; full suite 331 passed, 3 failed at that point (search fixed since; `world.spec`
needs the wasm artefact; runs loading-state flaked once under 14m load).

**gate-affected.sh status:** ran past BUSY and base checks on `c8c270f239`; check 1b now passes
claims intake and `action-residuals.py --check`. Remaining red in check 1b is RUP-SHORTCUT.6
design-pack receipts:
- T16/T2/T4 receipts: refreshed (T2 in `18c4c2bae2`; verify T16/T4 are the main-recorded ones
  and check green).
- GEMBA-WALK-gate receipt: content-bound to walk files the lane changed
  (`apps/walk/src/router/registry.js`, `docs/evidence/walk-census.json`,
  `scripts/build-walk-coverage.py`). Re-record needs `check-gemba-walk-gate.py --run` to pass
  the full walk Playwright suite INCLUDING `e2e/world/world.spec.ts` (`data-engine="ecs"`),
  which requires the walk-game wasm build (published `game.nonagentic.ai/pkg/walk_world_bg.wasm`
  answered 404 on 2026-12-23; local wasm32 target exists only on toolchain 1.100.0 and
  wasm-bindgen 0.2.130 CLI is not installed). Re-run on a host with the wasm artefact (or CI's
  bevy e2e env) once the PR exists; the gate command is
  `python3 scripts/check-gemba-walk-gate.py --run` with the stack from `scripts/walk-local.sh`
  (start Postgres/Redis/server, `migrate --dev-seed`, `migrate --process-catalogue --tenant
  dev-a`, fetch wasm into `apps/walk/pkg/`).

**Known environment traps:** shared `target/claude` gets overwritten by parallel sessions — if
`unknown scope "research:write"` or `no variant ResearchWrite` appears, `touch
crates/proof-core/src/lib.rs crates/actions-derive/src/lib.rs` and rerun; prepend
`~/.local/share/betterleaks-1.10.1/bin` to PATH for commits; server needs all three DB URLs
(`DATABASE_URL`, `DATABASE_LISTEN_URL`, `DATABASE_MIGRATE_URL`) or it falls back to the default
runtime URL.

**Still open:**
1. GEMBA-WALK receipt re-record (wasm/Playwright environment, above) and one final
   `bash scripts/ci/gate-affected.sh`; no code defect known.
2. The single PR remains owner-gated: push lane + open one non-draft PR only when the owner asks.

---

## Session handoff (2026-12-23, session 6 — R1–R16 audit + fix pass, static-only)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, local commits only
(no push, no PR). Five read-only audit agents covered R1–R6 kernel, R7–R10 services, R11–R13
packs/engines, R14–R16, and lane-wide compile/consistency; five parallel fix agents closed the
confirmed findings (committed after this handoff):
- **Kernel/authz:** `approvals.request` refuses `research.*` gates (422 `research_gate_internal`);
  output-publish gate effect and `apply_output_publish_tx` re-check publish preconditions,
  sign-offs and dual-control quorum; reopened screening conflict clears unblinding so a fresh
  unblinding works (migration 0269); machine auto-exclusion cannot supersede a human decision;
  advisory lock on first-decision conflict race; plan/claim acceptance verifies evidence still
  resolves; snapshot/output verification rejects a NULL or mismatched result body; output
  prepare/compile require a locked protocol version; runtime DELETE revoked on research parent
  rows + delete-refusing triggers on immutable version rows (migration 0270).
- **Search/tools:** top-level `hit_count` sums discovery's reported total; explicit `sources`
  honoured over query-level sources; `discovery_work_year` range-checks i64 before casting;
  extract/appraise generate paths enforce evidence rights; `analysis_run` re-checks the pinned
  profile's `enabled_methods`; pending supersede gates match the successor; malformed profile
  schema declarations refused; screening queue/decisions share one visibility predicate.
- **Outputs/surfaces:** `verify_output_tx` checks snapshot_hash/manifest_hash; Polish HTA
  "Źródła" heading and claim/observation labels; `/research/evidence` trace failures no longer
  kill the screen; business brand-fact views render real `set_title`/`brand_facts` columns (e2e
  mocks updated).
- **Tests:** mapping_accept evidence/reviewer, r17 corpus id path, r16 reverse-read 64-hex hash,
  r17 manifest spec inputs; PLAN query cap corrected to 1–25.
- Ledger now 266 migrations; static gates green at HEAD. **Still blocked in static-only mode:**
  `served-spec.lock.json` regeneration (needs a built server binary — 94 actions stale) and every
  Rust compile/test run including the new audit tests, queued for the deep-validation session.

---

## Session handoff (2026-12-23, session 5 — R16 committed, R17 gap closure, static-only)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, local commits only
(no push, no PR; shared worktree, static-only validation per owner working mode).
Session commits:
- `8c50934695` **R16 full capability completion** — R16-A/B/C committed as one commit (75 files,
  migrations 0265–0268, kernel store helpers, action/consumer wiring, org/profile/process/surface
  completion). Static gates green.
- **R17 gap closure** (committed after this handoff) — the five-domain audit (business, AHTAPol,
  legal, CS, cross-cutting) confirmed 12 gaps, all closed:
  - **R17-A** profile⇄pack entitlement: `packs_for_method` (catalogue-derived) +
    `evidence-synthesis` also provides `experiment`; business screening adds `uncertain` and drops
    `meta_analysis`; ahtapol drops `experiment`, adds discovery kinds and 14-job `role_mappings`;
    cs/legal/business source_kinds include discovery kinds. `crates/store/tests/research_r17_profiles.rs`.
  - **R17-B** action enforcement: any enabled+installed providing pack admits the method
    (`enforce_analysis_pack_tx`); mapping_propose checks `claim_kinds`; protocol_version validates
    `outcome`; corpus_add/evidence_capture/search_run enforce pinned `source_kinds`; repo_capture
    types sources `repo`, merges profile rights and refuses `store: false` (409).
    `crates/actions/tests/research_r17_actions.rs` + updated R16/repo_capture tests.
  - **R17-C** legal manifests pin accepted terminology mappings (analysis + output contexts,
    canonical body, drift checks in snapshot_verify/verify_output_tx), shared helper
    `accepted_mapping_manifest_tx`. `crates/store/tests/research_r17_manifests.rs`.
  - **R17-D** `research.output_signoff` grant on the three HTA role-authority jobs.
    `crates/store/tests/research_r17_org.rs`.
  - **R17-E** `/research/business` web gate + walk action-map grant include
    `strategy.brand_fact_by_research`.

**Validated at HEAD (static only):** fmt, migration ledger 264, registry invariants 1349 actions,
data architecture 358 tables / 4460 columns, data governance, agent wiring + self-test, walk
coverage 90 routes / 1349 actions, walk route grounding 0 unmapped, ui-parity, apps/walk npm
tests 85/85, early-gate. **No cargo compile/clippy/test run, no served-spec.lock regeneration**
this session (owner: static-only until the deep-validation request).

**Still queued for the deep-validation session (not yet run):**
1. Compile everything (cargo-guard.py) and run the research store + action suites including the
   new R17 binaries (`research_r17_profiles`, `research_r17_manifests`, `research_r17_org`,
   `research_r17_actions`) plus the R16 suites (`research_r16_kernel`, `research_r16_actions`,
   `research_r16_seed`) and the full research list.
2. Build the server binary and regenerate `served-spec.lock.json` (97 new actions since R12-C;
   registry at 1349), then `python3 -I scripts/ci/walk-grounding-check.py --actions --served
   served-spec.lock.json`.
3. `bash scripts/ci/gate-affected.sh`; then (only when the owner asks) push the lane and open the
   single non-draft PR.

**Environment note:** brew's betterleaks 2.0.3 breaks the secret-scan hook; prepend
`~/.local/share/betterleaks-1.10.1/bin` to PATH for commits.
**Shared-target note:** the shared `target/claude` can reuse a stale `conveyor-actions-derive`
artifact built from the main checkout; `touch crates/actions-derive/src/lib.rs` forces rebuild.

---

## Session handoff (2026-12-23, session 4 — R16 implemented, targeted Phase 0 run + clippy)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, local commits only
(no push, no PR). Session commits:
- `b314fb012c` **R16-0** — the three queued red tests proven green (targeted run: org template 2/2,
  screening 11/11, legal 7/7) + clippy clean: migration 0263 department names unique per industry;
  migration 0264 dedupe-cluster append-only trigger + runtime grants keep UPDATE for the
  `FOR UPDATE` resolution lock; flow-identification test and legal mapping test commit setup
  before probe transactions.
- **R16-A/B/C** (committed after this handoff) — store kernel migrations 0265–0268 and helpers;
  research/strategy action wiring; seed/org/process/surface completion. See `PLAN.md` § R16 and the
  three `@verify=R16.x` acceptance rows.

**Validated at HEAD (static only unless noted):** fmt, migration ledger 264, registry invariants
1349 actions, data architecture 358 tables / 4460 columns, data governance, agent wiring +
self-test, walk coverage 90 routes / 1349 actions (`--check --game` + self-test), walk route
grounding 0 unmapped, ui-parity, apps/walk npm tests 85/85, early-gate. Clippy `-D warnings`
store+actions all targets was run on the integrated R16 tree (see commit). **No R16 test binaries
were run** (only the Phase 0 targeted run above); no `served-spec.lock.json` regeneration.

**Still queued for the deep-validation session (not yet run):**
1. Build the server binary and regenerate `served-spec.lock.json` for the 97 new actions since
   R12-C (registry at 1349; the served lock still carries only the 8 pre-lane `research.*` rows),
   then `python3 -I scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json`
   (walk action map now grants the five strategy consumer actions at the new `/research/business`
   route; the action-map grants for the other lane actions are already present).
2. Run the full research store + action suites with Docker Postgres (which also exercises the
   R16 tests for the first time): store `research_r16_kernel`, `research_r16_seed`,
   `research_output`, `research_analysis`, `research_screening`, `research_compat`,
   `research_consumers`, `research_legal`, `research_org_template`, `research_activation`,
   `research_profiles`, `research_profile`, `research_tools`, `organisation`,
   `seed_organisation_limits`; actions `research_r16_actions`, `research_profile_schema`,
   `research_repo_capture`, `research_compat`, `research_mapping`, `strategy_capability`,
   `research_tools`, `research_analysis_engines`, `registry`, `parity_http_mcp`,
   `work_package_gate_chain`. Expect to verify the counts asserted by R16-C (organisation 76/31
   for nonagentic, AHTAPol skipped 33, research template 37, job limits 60; business activation
   34 org rows / 3 packs).
3. `bash scripts/ci/gate-affected.sh`; then (only when the owner asks) the single PR.

**Environment note:** brew's betterleaks 2.0.3 breaks the secret-scan hook; prepend
`~/.local/share/betterleaks-1.10.1/bin` to PATH for commits.
**Shared-target note:** the shared `target/claude` can reuse a stale `conveyor-actions-derive`
artifact built from the main checkout (which lacks the research scopes); `touch
crates/actions-derive/src/lib.rs` forces the rebuild.

---

## Session handoff (2026-12-23, session 3 — R15 implemented, static-only)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, local commits
only (no push, no PR). R15-A…E are committed on the lane (five commits after `d287d5b640`):
- **R15-A kernel correctness** — renderer accepts the canonical `locale`/`headings`/`labels` and
  the legacy `language`/`sections` shapes; seeded templates canonical (Polish headings on HTA);
  `crates/store/src/research_rights.rs` + `409 rights_denied` at `research.evidence_get` /
  `research.source_get` / `research.output_compile` / `research.output_export`; analysis and
  output manifest context (protocol/corpus/profile versions, sources, prompts, supersessions,
  rights, translation); screening policy binds a sealed corpus version and enforces
  `max_machine_exclusions` / `max_false_exclusions` / `max_false_exclusion_rate`.
- **R15-B CS repo evidence** — `research.repo_capture` over `repo_snapshot`/`repo_read` inside
  the existing `docs/` allow-list; `cs-research` `repo_evidence` schema.
- **R15-C AHTAPol depth** — `guideline-intelligence` pack + `guideline_extraction` schema;
  PRISMA identification counts from `research_search_run`; `research.output_signoff` +
  `research.output_publish` gated on every `publication.signoff` role (human-only; the
  `legal_governance` role refused `409 position_vacant` while the seat is vacant); bilingual
  `language`/`translation_status` fields on evidence and claims, rendered in claims/CSV/manifest.
- **R15-D business and legal** — migration `0262_research_brand_guideline.sql`:
  `strategy_brand_fact_research` (+ `strategy.brand_fact_cite_research` /
  `strategy.brand_fact_research`) and `research_guideline` (ordinary, non-canonical;
  `research.guideline_register` / `research.guideline_get`); profile-scoped mapping
  method/confidence and jurisdiction/authority_type validation.
- **R15-E org + toolkit seed** — `seed/organisation.json` positions 4 → 29 (research + AHTAPol
  seats); one department RACI `A` per research department; `seed/toolkits/research.json` 13 tools
  + `timeout_class`, still `draft`; `seed/tool_provenance.json` rows.

**Static gates at HEAD:** fmt, migration ledger 258, registry invariants 1348, data architecture
358 tables, data governance, agent wiring + self-test, walk coverage 89 routes / 1348 actions
(0 gaps, self-test 0 failing), walk grounding 0 unmapped, ui-parity, apps/walk npm tests 85/85,
early-gate, T14 toolkit-gate self-test. **No Rust compile, no test run, no
`served-spec.lock.json` regeneration this session (owner decision: static-only).**

**Still queued for the deep-validation session (not yet run):**
1. The three Phase 0 failures from session 2 remain unfixed/unverified:
   `research_org_template::research_template_lands_in_its_own_industry_departments_over_hta`
   (department uniqueness collision), two `research_screening` dedupe-cluster 42501 failures
   (grants vs `resolution_resolve_tx`) and the `research_legal` terminology-mapping test hang.
   Note: the R15-E test `research_org_template::research_template_seats_and_raci_cover_every_department`
   and the updated `organisation.rs` AHTAPol count (33) also wait for a real run; the old count
   (19) did not include the HTA `legal_governance_owner` seat and would already have been red.
2. Compile everything and run the research store + actions suites:
   `research_output`, `research_analysis`, `research_screening`, `research_compat`,
   `research_consumers`, `research_legal`, `research_org_template`, `organisation`, plus the
   action suites `research_profile_schema`, `research_repo_capture`, `research_compat`,
   `strategy_capability`, `research_tools`, `registry`, `parity_http_mcp`.
3. `served-spec.lock.json` is stale: 14 new actions since R14 (`research.repo_capture`,
   `research.output_signoff`, `research.guideline_register`, `research.guideline_get`,
   `strategy.brand_fact_cite_research`, `strategy.brand_fact_research` + the R14 + R13 set —
   registry now 1348 actions). Build the server binary, run
   `bash scripts/ci/served-spec-lock.sh --binary <path> --write`, then
   `python3 -I scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json`.
4. `bash scripts/ci/gate-affected.sh`; then (only when the owner asks) the single PR.

---

**Lane:** `lane/research-capability` · **Worktree:** `.worktrees/research-capability` ·
**Design:** `README.md` · **Plan:** `PLAN.md` · **Scientific map:** `SCIENTIFIC-COMPAT.md` ·
**Tracking issue:** #3423.

## Session handoff (2026-12-23, head `5dfa5c2b8f`, tree clean, nothing pushed)

- **Worktree:** `.worktrees/research-capability` · **Branch:** `lane/research-capability`
  (ahead of origin/lane; origin/main merged at `aaf9a6d84f`).
- **Commits this session:** `aaf9a6d84f` merge origin/main + renumber research migrations
  0247–0257; `be518cd76b` R13-A capability packs; `8878981caf` constraint-collision fixes;
  `f92442c792` R13-B search execution; `5dfa5c2b8f` R13-C/D engines + profile schemas + the
  agent-audit fixes (see PLAN.md § R13 "Post-implementation audit" and "Where things stand").
- **Validated:** static gates green at `5dfa5c2b8f` (fmt, migration ledger 256, registry 1339,
  data architecture 356 tables, data governance, agent wiring, walk coverage/grounding/parity,
  walk npm tests; early-gate green before the final commit). Postgres tests run green during
  the session: store research_pack (2), research_search (2), research_profiles (8 before the
  last two test additions), research_activation (3), research_analysis method vocabulary, and
  actions research_pack (1), research_search (2) — run *before* the audit-fix commit.
- **NOT yet verified on `5dfa5c2b8f`:** the final compile-check was interrupted by the session
  handoff; the last edits after the previous clean compile-check are the enabled_methods hook,
  the terminology block consolidation, the candidate cap/25-query limit, the contract
  filename scan and the new tests. Re-run: compile-check of conveyor-store + conveyor-actions
  `--all-targets`, then the store `research` suite and the actions `research_pack`,
  `research_search`, `research_analysis_engines`, `research_profile_schema`, `research_compat`
  tests (with `cargo-guard.py`), then clippy `-D warnings`.
- **Still to do before the PR:** regenerate `served-spec.lock.json` from a built server binary
  (84 new actions), run `walk-grounding-check.py --actions --served served-spec.lock.json`
  (grants + 2 strategy exemptions are now in the action map), then
  `bash scripts/ci/gate-affected.sh`. No push, no PR this session.
- **Environment note:** brew upgraded betterleaks to 2.0.3 mid-session, breaking the shared
  secret-scan hook; the pinned 1.10.1 binary is at `~/.local/share/betterleaks-1.10.1/bin` and
  must be prepended to PATH for git commits/pushes.

## Working mode (owner direction, 2026-12-22)

One long-lived worktree shared across sessions and agents. **No push to GitHub** — slices are
committed **locally** on `lane/research-capability`; validation is **static only** (`cargo fmt
--check`, the offline scripts below, no Rust compile). After several sequential sessions the owner
asks for deeper local validation, then for exactly **one** PR for the whole lane. The R13 session
(2026-12-23) was granted that deeper local validation (cargo via cargo-guard, Postgres tests via
Docker testcontainers) and is recorded under "Where things stand"; the standing mode for the
next slices reverts to static-only unless the owner says otherwise.

Static gates after every slice (all offline, no compile):

```bash
cargo fmt --all -- --check
python3 scripts/check-migration-ledger.py --check
python3 scripts/check-registry-invariants.py --root . --check
python3 scripts/check-data-architecture.py --check
python3 scripts/check-data-governance.py --check
python3 -I scripts/check-agent-wiring.py && python3 -I scripts/check-agent-wiring.py --self-test
bash scripts/ci/early-gate.sh
# surfaces (R10): the walk census, the route grounding, the UI parity ledger and the walk tests
python3 scripts/build-walk-coverage.py --check --game
python3 scripts/build-walk-coverage.py --self-test
python3 -I scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json
python3 scripts/build-ui-parity.py --check
(cd apps/walk && npm test)
```

`check-data-architecture.py --check` was missing from the R1 list and R1 left it red (three
uncatalogued tables, the `project` unique target); R2 fixed it. Run it every slice: a new table
needs a catalogue entry (table + every column: definition, glossary term, owner, classification,
retention class) and a `CONTEXT_RULES` match; `--write` regenerates the catalogue JSON, the
Markdown section, the ERD and `docs/design/architecture.js` once the authored fields are set.

## Where things stand (2026-12-23, after R13)

- **`origin/main` merged into the lane (aaf9a6d84f); research migrations renumbered 0247–0257
  over main's 0239–0246.** Derived counts re-baselined: registry 1339 actions after R13,
  Scope::ALL 87 (`research:read|write` + `erp:write`), data architecture 356 tables, walk census
  89 routes. Fresh-Postgres migration run fixes: 0249/0252/0256 automatic constraint-name
  collisions; seeded `position_authority` action renamed `research.protocol_lock` (one dot).
- **R13 implemented locally (owner decisions 2026-12-23: all four slices; local compile + tests
  authorized; stop local, PR-ready):**
  - R13-A capability packs — migration 0258 `research_pack` (append-only, forced RLS);
    `crates/store/src/research_pack.rs` seven-pack catalogue; actions
    `research.pack_install|pack_get|pack_list`; activation installs `enabled_packs`;
    store/action tests @verify=R13.1.
  - R13-B search execution — migration 0259 `research_search_run`; `research_search.rs`;
    actions `research.search_run|search_run_get|search_runs` executing each strategy query via
    `discovery.search`, registering deduplicated sources, typed 503 `discovery_unavailable`;
    tests @verify=R13.2.
  - R13-C wider analysis engines — migration 0260 widens the method CHECK; `ANALYSIS_METHODS`
    7 → 11; in-process `diagnostic_accuracy`, `decision_tree`, `markov_cohort`, `experiment`;
    tests @verify=R13.3.
  - R13-D profile schema completeness — all four profiles declare question/eligibility/
    extraction/appraisal/outcome schemas, transitions, gates, enabled packs/methods,
    terminology bindings; `validate_extraction_fields` / `check_appraisal_framework` enforce
    them on `research.extract_propose` / `research.appraise_draft` for pinned projects;
    tests @verify=R13.4.
  - Local validation so far: compile check via cargo-guard on conveyor-store + conveyor-actions
    `--all-targets` clean; clippy -D warnings clean for both crates (pre-R13-D); Postgres tests
    run green: store research_pack / research_search / research_profiles (8) /
    research_activation (3) / research_analysis method vocabulary; actions research_pack /
    research_search (2).
  - Environment note: brew upgraded `betterleaks` to 2.0.3 mid-session, which breaks the
    machine secret-scan hook (1.x CLI + `.betterleaks.toml` schema). The pinned 1.10.1 binary was
    fetched to `~/.local/share/betterleaks-1.10.1/bin` and prepended to PATH for commits.
  - **Post-implementation audit (2026-12-23):** three fresh read-only audits (R13 additions,
    R1–R12 lane code, surfaces/docs); the confirmed defects were fixed (see PLAN.md § R13
    "Post-implementation audit"): discovery 4xx vs unavailable status mapping, openalex/s2 work
    identifiers + all-identifier dedupe, strategy databases default sources, executable query
    vocabulary validated at strategy create, schema hints in generation prompts, appraisal
    judgement validation, finiteness guards, profile seed version refresh, hardened profile
    validators, human-only `research.dedupe_resolve` (removed from the process agent),
    industry-scoped department lookups (+ cross-template test), analysis spec protocol-version
    project anchor, shared `source_identity_hash`, hardened screening policy CHECK and conflict
    trigger, read-ceiling seed grants, list/read input validation, aborted-tx test fixes,
    `research_terminology_mapping` rename (migration 0253 + store module), data-architecture
    replay honouring auto-named `DROP CONSTRAINT`, walk action-map grants for the 82 research
    actions + 2 strategy exemptions, e2e mocks for `pack_list`/`protocol_get`, stale doc
    migration numbers/counters.

- **R7–R10 audit (owner decision 2026-12-22: audit before R11):** three read-only static audits
  of R7/R8, R9 and R10; the confirmed defects were fixed in the same commit set —
  - R9: `research_import_record.ordinal` (migration 0256) for deterministic submission order;
    a non-object submitted record is quarantined wrapped in `{"value": ...}` (never a CHECK
    500); a NULL `project_id` on the protocol version's protocol is a typed
    `invalid_value`; `meta.<key>: null` falls back to the nested identifier; export create is
    idempotent under a concurrent duplicate (`ON CONFLICT DO NOTHING` + read-back) and
    pre-checks the JSON document; `cite_research_tx` pre-checks the strategy claim;
    `strategy.claim_add` declares `research:read`/`research:write`; the SCIENTIFIC-COMPAT map
    gains the `stages` family; `research_consumers.rs` / `research_legal.rs` append-only probes
    run in their own transactions (a refused statement aborts its tx).
  - R8: `source_resolve` NotFound returns the requested identifier; `valid_hash` is lowercase
    hex only; `mapping_propose_tx` ties the protocol version to the project; `appraise_draft`
    `generate=true` includes the observation/claim body (and 404s first); `source_resolve`
    validates rights/origin before dedupe and stamps the discovery origin only on the discovery
    branch; `PMID:` parses case-insensitively; the R8.2 test restores the discovery env var.
  - R10: dedupe resolution reads the nested `current_resolution.resolution`; the walk analysis
    destination reads `intact` (not `verified`); `research.protocol_get` is a read in the walk
    catalog and in the web console (which now has a protocol detail panel); web empty states
    name an absent read (`research.X is not in this role's manifest`) instead of claiming no
    data; `research.protocol_get` literal restored for the walk-read parity.
  - Catalogue: `research_import_record.ordinal` (+ glossary term), `data-entities.json` and
    generated architecture artefacts regenerated.
- **R11 research governance implemented and committed locally (2026-12-22):** the research
  governance board (`governance_body` `research_governance_board`, draft), its standing
  `meeting_type` (`research_governance_review`), the `research_lead` /
  `research_governance_owner` seats (the legal seat stays vacant), RACI `A` over the research
  governance department, `accountable_holder_tx`, and the RACI accountable enforcement on
  `research.protocol_lock` (request: `research_accountable_missing` / `position_vacant` /
  `research_accountable_is_requester`; decide effect: only the accountable holder,
  `research_accountable_required`). No migration. Tests
  `crates/store/tests/research_governance.rs` (`@verify=R11.1`, `R11.2`) and
  `crates/actions/tests/research_governance.rs` (`@verify=R11.3`).
- **R12 orchestration, consumer activation and evidence-review compat implemented and committed
  locally (2026-12-23: R12-A `c308c56e1f`, R12-B `6f22739575`, R12-C `d20b5d5946`, docs
  `888a17abb1`; static gates green; compile-time validation deferred):**
  - **R12-A orchestration** — `seed/catalogue.json` gains eight research phase card types
    (`research_protocol`, `research_corpus_curation`, `research_screening`,
    `research_extraction`, `research_appraisal`, `research_synthesis`, `research_analysis_run`,
    `research_publication`) on the `research` project type's `card_types` and lane-flow matrix
    (card types 87 → 95); eight type files `seed/processes/types/research_*.yaml` with
    four-stage processes and SOPs (process catalogue 292 → 324 processes, 73 → 81 type files);
    `seed/processes/maps.yaml` gains the `research` process map (nine phases in order; maps
    3 → 4); `seed/organisation.json` research jobs gain `research.*` grants; test
    `crates/store/tests/research_orchestration.rs` (`@verify=R12.1`).
  - **R12-B consumer activation** — `crates/store/src/seed_organisation.rs` gains the four
    research consumer specs (`business`, `ahtapol`, `cs`, `legal`) and
    `seed_research_activation(pool, tenant_slug, consumer)` (research organisation template +
    consumer profile + starter research project pinned to the active profile version + anchored
    starter protocol version 1 + project RACI `A` naming the vacant `research_lead` seat;
    idempotent); CLI `migrate --research-activation --tenant <slug> --research-consumer
    <business|ahtapol|cs|legal>` in `apps/server/src/main.rs`; test
    `crates/store/tests/research_activation.rs` (`@verify=R12.2`).
  - **R12-C evidence-review compat gaps** — migration `0257_research_compat_gaps.sql` adds the
    append-only, forced-RLS `research_evidence_snapshot` and `research_dedupe_run` (tables
    341 → 343; ledger 249 "research compat gaps"; runtime grants revoke UPDATE/DELETE); store
    helpers in `crates/store/src/research_compat.rs`; seven actions in
    `crates/actions/src/research.rs` (registry 1271 → 1278): `research.screen_stages`,
    `research.evidence_snapshot`, `research.evidence_snapshot_get`,
    `research.evidence_snapshot_list`, `research.dedupe_run`, `research.dedupe_runs`,
    `research.object_revise`; walk-game `screens.json` / `research_catalog.rs` name all 84
    research actions (77 → 84), `apps/walk` destinations and `apps/web` research screens gain
    the new controls, census re-frozen (`docs/evidence/walk-census.json`, actions 1278);
    `SCIENTIFIC-COMPAT.md` rows `stages`, `research-objects`, `evidence-snapshots`,
    `deduplication-runs` move to `covered`; tests `@verify=R12.3` in
    `crates/store/tests/research_compat.rs` + `crates/actions/tests/research_compat.rs`.

- R0 (design + plan) committed on the lane, baseline `origin/main@e14904175c`.
- **R1–R8** implemented and committed locally (see git log and the sections below; unchanged from
  the previous handoff).
  - R1 research org + profile; R2 source/protocol/corpus + `research:*` scopes; R3 evidence spine
    + interpretation ceiling; R4 PRISMA screening + dedupe; R5 analysis spec/run/manifest;
    R6 output compile + publication gate; R7 legal profile (mapping, denylist, seed);
    R8 research tools + `research` toolkit (draft).
- **R9-A implemented on the lane, committed locally, static gates green (owner decisions,
  2026-12-22):** consumers and profiles —
  - `migrations/0255_research_consumers.sql` — `strategy_claim_research` (append-only,
    tenant-scoped, forced RLS; `strategy_claim_id`, `research_claim_id`, optional
    `research_evidence_id`, relation `supports|refutes|context`; composite FKs; two partial unique
    indexes; `strategy_claim_tenant_id_key UNIQUE (tenant_id, id)` added to `strategy_claim`; the
    `guard_strategy_claim_research_insert` trigger refuses an unaccepted research claim or an
    evidence row not linked to it; the `refuse_strategy_claim_research_rewrite` trigger makes the
    table append-only). Ledger `(247, "research consumers")`; grants revoke UPDATE/DELETE.
  - `crates/store/src/strategy_research.rs` — `validate_research_cites_tx`,
    `insert_research_cites_tx`, `cite_research_tx`, `list_by_strategy_claim_tx`,
    `list_by_research_claim_tx`, `ensure_accepted_tx` (a superseded/rejected cited claim fails
    the consumer).
  - `crates/actions/src/strategy.rs` — `ClaimAddIn.research_claims` (validated BEFORE the claim
    insert; an unaccepted research claim is `409 research_claim_not_accepted`, no claim row
    written), `ClaimOut.research`, new `strategy.claim_research` (read) and
    `strategy.claim_cite_research` (draft-only append); `strategy.claim_use` refuses a claim
    whose cited research is no longer accepted. Registry 1263 → 1265; mirrors regenerated.
  - `seed_organisation.rs` — generic `seed_research_profile(pool, slug, key)` +
    `seed_research_profiles(pool, slug)`; definitions `business_research_profile_definition`,
    `ahtapol_hta_profile_definition`, `cs_research_profile_definition`; keys
    `business-research`, `ahtapol-hta`, `cs-research` (`RESEARCH_PROFILE_KEYS`);
    `migrate --research-profiles --tenant <slug>` in `apps/server`. The legal profile wrapper is
    unchanged (`--legal-research-profile`).
  - `docs/plans/research-capability/SCIENTIFIC-COMPAT.md` — the evidence-review route-family map
    to the research primitives (covered / partial / app-only). Owner decision: `apps/scientific`
    evidence-review is **kept and enhanced**, never retired; blog ledger unification is **out**
    (blogs/videos are outputs).
  - Catalogue + glossary for `strategy_claim_research` (338 tables); tests
    `crates/store/tests/research_profiles.rs` (`@verify=R9.1`, `R9.2`),
    `crates/store/tests/research_consumers.rs` (`@verify=R9.3`), extended
    `crates/actions/tests/strategy_capability.rs` (`@verify=R9.3`), and the static map check
    `scientific_evidence_review_families_are_mapped`.
- **R9-B implemented on the lane, committed locally, static gates green (owner decisions,
  2026-12-22: all four gap groups this session; `apps/scientific` owns the review lifecycle and
  review jobs; no HTTP client between the two apps):**
  - `migrations/0256_research_compat.sql` — `research_import_batch` (counts check
    record_count = imported + quarantined), `research_import_record` (imported/quarantined with a
    closed-set `quarantine_reason`), `research_export` (published-output guard trigger, content
    key `(tenant_id, output_id, bundle_hash)`); all three append-only and tenant-RLS. Ledger
    `(248, "research compat")`; grants revoke UPDATE/DELETE.
  - `crates/store/src/research_compat.rs` — `screening_queue_tx` (blinded queue + stage counts),
    `import_batch_create_tx` / `import_list_tx` / `import_records_tx` / `quarantine_list_tx`,
    `export_create_tx` / `export_verify_tx` and the canonical `export_bundle_manifest`.
  - `crates/actions/src/research.rs` — six actions (registry 1265 → 1271):
    `research.screen_queue`, `research.import_create`, `research.import_get`,
    `research.quarantine_list`, `research.output_export` (`422 output_not_published`),
    `research.export_verify`.
  - `seed_organisation.rs` — `ahtapol-hta` definition gains a `screening` block whose `decisions`
    cover the app's closed decision vocabulary; `SCIENTIFIC-COMPAT.md` rows updated (queue,
    exports, imports/records/quarantine `covered`; lifecycle + review-jobs `app-only by design`);
    superset test in `research_profiles.rs`.
  - Catalogue + glossary for the three tables (341 tables); tests
    `crates/store/tests/research_compat.rs` (`@verify=R9.4`–`R9.6`) and
    `crates/actions/tests/research_compat.rs`.
- **R10 implemented on the lane, committed locally, static gates green (owner decisions,
  2026-12-22: full R10 in one session; six top-level console routes; a new research room on T1;
  all 77 `research.*` actions named explicitly in the walk catalog):**
  - `apps/web/src/screens/research.rs` — six destinations `/research/protocols|corpus|screening|evidence|analysis|outputs`;
    every read goes through `research.*` gated on the manifest, every write opens `ActionSheet`;
    `/research/evidence?claim=<id>` renders the claim trace (claim → evidence → source →
    document hash, `research.claim_trace`). `app.rs` routes + `destination_label`; `status.rs`
    `Research` NAV group and six T1 rooms in `BUILDING`; `apps/web/e2e/research.spec.ts`
    (`@verify=R10.1`, `R10.2`).
  - Walk — `scripts/build-walk-coverage.py` (`ROOMS` gains `research`, six `ROUTES` rows);
    `crates/walk-world/data/building.json` home room `research` on T1;
    `crates/walk-game/data/building.json` research room on level 3 (T1) and its `building.rs`
    room-count test (72 → 73); `crates/walk-game/data/destinations.json` six rows;
    `crates/walk-game/data/screens.json` six screens at level 3 naming all 77 `research.*`
    actions (reads with `@` placeholder chains; the rest as action buttons);
    `crates/walk-game/tests/research_catalog.rs` (`@verify=R10.1`); census re-frozen
    (`docs/evidence/walk-census.json`, routes 88, actions 1271) and `apps/walk/data/world.json`
    regenerated; `apps/walk/src/destinations/research-*.js` six destinations + common helpers,
    `apps/walk/src/router/routes/research.js` composed in `registry.js`,
    `apps/walk/features/research.feature` (six `@route` scenarios),
    `apps/walk/e2e/research/research.spec.ts`; `docs/evidence/ui-parity.{json,md}` regenerated.
  - Static gates green: the walk set above (`--check --game` 0 gaps; grounding 88 routes/0
    unmapped; `--self-test` 0 failing; `ui-parity --check`; `apps/walk` node tests 85 pass).
- **Compile status (targeted check, owner-approved this session 2026-12-22):**
  `cargo-guard.py clippy -p conveyor-store -p conveyor-actions --all-targets -- -D warnings` is
  clean; `cargo-guard.py check -p conveyor-web -p walk-game -p walk-world -p conveyor-server`
  is clean. The first compile fixes made: three untyped `query_as` sites (`research_corpus.rs`,
  `research_dedupe.rs`), `research_denylist.rs` unit test (`expect_err`), a moved `String` in
  `research_compat.rs` export create, and clippy lints (`too_many_arguments` allows, boxed
  `SourceOut` in `SourceResolveOut::Resolved`, `then_some`). Tests were type-checked, not run.
  Note: the shared `target/claude` directory can hand back stale proc-macro/crate artifacts
  from another worktree; `touch` the source when a macro error looks impossible.
- **Not yet validated (deferred to the deep-validation step, needs a database and a browser):**
  - `served-spec.lock.json` is **stale** — 78 new research/strategy actions since R1 (63 through
    R8 + 2 in R9-A + 6 in R9-B + 7 in R12-C) change the served OpenAPI (regenerate with the
    server's `--print-openapi --write-lock` flags before any PR). Then add the
    `walk-action-map.json` grants for the six research scenarios and run `python3 -I
    scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json` (it cannot
    pass while the lock carries only the 8 pre-existing `research.*` actions).
  - Compile/run: `apps/web` (the new `screens/research.rs` and `status.rs` tests), `crates/walk-game`
    (`research_catalog.rs`, the `building.rs` room-count test), the walk client `tsc --noEmit`
    (`apps/walk`, no `node_modules` installed), and the Playwright specs
    `apps/web/e2e/research.spec.ts` + `apps/walk/e2e/research/research.spec.ts`.
  - Run `cargo test -p conveyor-store --test integration research_profile`,
    `research_protocol`, `research_evidence`, `research_screening`, `research_analysis`,
    `research_output`, `research_legal`, `research_tools`, `research_consumers`,
    `research_profiles`, `research_governance`, `research_orchestration`,
    `research_activation`, `research_compat`, the organisation tests
    (`crates/store/tests/organisation.rs`, `s07_seed.rs`, `seed_organisation_limits.rs`,
    `process_seed.rs`), `crates/actions` registry/parity tests and `strategy_capability`,
    `process_catalogue`, `research_compat`, then `bash scripts/ci/gate-affected.sh`.
  - None of the R1–R9 Rust has been compiled. First places to look for type errors: the R9-A
    files (`strategy_research.rs`, the strategy.rs additions, `seed_organisation.rs`'s profile
    section, `research_profiles.rs`, `research_consumers.rs`), then `research_output.rs` (store +
    test), the R6 half of `crates/actions/src/research.rs`, the `apply_research_gate_effect_tx`
    output arm, `research_analysis.rs`, the R5 half, `research_screening.rs`,
    `research_dedupe.rs`, and `crates/actions/Cargo.toml`'s `conveyor-scientific` edge.
  - R7 places: `research_mapping.rs`, `research_denylist.rs`, the mapping half of
    `crates/actions/src/research.rs`, the `research_deny_guard` emission in
    `crates/actions-derive/src/lib.rs`, `seed_legal_research_profile` in `seed_organisation.rs`,
    the `--legal-research-profile` wiring in `apps/server/src/main.rs`, `research_legal.rs` tests.
  - Static review of R1–R3 (2026-12-22) already fixed: None-actor binds violating the lifecycle
    CHECKs in profile activate / protocol lock / corpus seal / observation reject+accept / claim
    reject+accept; observation and claim content hashes now hash the trimmed values stored;
    `proposed_by_kind` and `research_source` field validation added before the INSERT.
- **Deliberately not in R1–R12:** retiring `apps/scientific` evidence-review (owner: never);
  blog ledger unification (owner: out of scope); the R8 toolkit's live probe/live-call receipt
  (stays with the publication step); the canonical regulatory model and a seated
  legal-governance seat holder (ADR + owner gate; the seat stays vacant). The RACI `A` over the
  research-governance department and the `governance_body` + standing `meeting_type` landed in
  R11.

## First steps

**R0–R13 are all implemented on the lane** (R13 is the latest slice; local commits, static
gates green; R13 compile + targeted Postgres tests run locally). No slice is outstanding. The
next steps (when the owner asks) are the remaining pre-PR validation:

1. Read `README.md`, `PLAN.md` and `SCIENTIFIC-COMPAT.md`; `git status` in the worktree (expect
   the R13 state: merge commit, R13-A/B/C/D and docs committed; nothing staged).
2. Finish local validation: run the remaining research action/store tests not yet executed in
   this session (list above), regenerate `served-spec.lock.json` from a built conveyor binary,
   add the research grants to `docs/evidence/walk-action-map.json`, run
   `walk-grounding-check.py --actions` and `bash scripts/ci/gate-affected.sh`.
3. Fix whatever remains, then push the lane HEAD to `issue/<lead-n>-<slug>` and open exactly
   **one** non-draft PR (`Closes #3423` is not a delivery unit; use the unit issue's `Closes`
   line).
4. Do not create the canonical regulatory model: the ADR + seated legal-governance owner gate
   stays closed; the seat remains vacant unless the owner appoints a holder.
5. After any change: the static gates above, then a local commit.

## Boundaries that must not drift

- No new microservice, no separate research database, no graph database, no n8n orchestration.
- No canonical regulatory table/API/event/schema/migration/activation before the regulatory ADR is
  accepted by the architecture owner **and** a seated legal-governance owner; ordinary legal source
  documents may always be captured as source + document + evidence.
- Interpretation ceiling while the legal-governance seat is vacant: nothing above `machine_proposed`
  / `non_authoritative_summary` may be accepted.
- Automatic exclusion, appraisal, interpretation and publication stay human by default; an
  automation policy is tenant configuration and never code.
- Archived repos are reference only; no runtime dependency.
- `apps/scientific` evidence-review is kept and enhanced, never retired; blogs/videos are outputs,
  not a research profile.
- No human approval, owner, or ADR signature is ever written by a session.
