# Research capability — next session (long-lift lane)

## Session handoff (2026-12-23, session 2 — R14 implemented, validation started)

**State:** `.worktrees/research-capability`, branch `lane/research-capability`, local commits
only (no push, no PR). R14-A (business: `strategy.claim_by_research`, `market-research` pack,
enriched `business-research` profile), R14-B (AHTAPol: migration 0261, `cost_effectiveness`,
`budget_impact`, `rate_meta` engines) and R14-C (legal: `research.mapping_get`,
`research.mapping_for_term`, profile vocabularies, ceiling test) are committed on the lane.
Static gates green (ledger 257, registry 1342/1237 internal, data architecture 356 tables,
governance, walk census 89 routes/1342 actions, walk npm 85, early-gate, walk read parity);
`cargo-guard.py clippy -p conveyor-store -p conveyor-actions -p conveyor-actions-derive
--all-targets -- -D warnings` clean (exit 0).

**Validation findings (fix first in the next session):**
1. `research_org_template::research_template_lands_in_its_own_industry_departments_over_hta`
   FAILS: `duplicate key value violates unique constraint "department_tenant_name_key"`
   (Key (tenant_id, name)=(…, evidence) already exists) — `department` is UNIQUE
   `(tenant_id, name)` (migrations/0001_platform.sql:68) while the research template expects
   an `evidence` department per industry; `seed_research_organisation` inserts colliding names.
   Fix the seed (reuse/place into the existing department, or scope the uniqueness by
   industry with a migration) so both industries keep their departments per README §4.2.
2. `research_screening::dedupe_clusters_validate_membership_and_resolutions_supersede` and
   `flow_counts_equal_the_decision_rows_and_rebuild_identically` FAIL: `permission denied for
   table research_dedupe_cluster` (42501) — scripts/grants-runtime.sql revokes UPDATE/DELETE on
   `research_dedupe_cluster` (line 243) while `resolution_resolve_tx` (crates/store/src/
   research_dedupe.rs:447) writes the resolved cluster; align the resolution path with the
   append-only grant (write only `research_dedupe_resolution`, or relax the cluster lifecycle
   columns) and re-run.
3. `research_legal::a_terminology_mapping_is_proposed_accepted_and_immutable` was reported
   "running for over 60 seconds" and the suite hung (stopped after 46 min with the test binary
   still alive). Run it alone with `cargo-guard.py test -p conveyor-store --test integration --
   --exact research_legal::a_terminology_mapping_is_proposed_accepted_and_immutable
   --nocapture`; confirm whether it deadlocks on its own `dup_tx`/approval path or waits on a
   DB lock; fix; add a timeout guard if it is a test-only lock.
4. All new R14 store tests passed: `research_consumers::reverse_lookup_lists_strategy_claims_
   with_approval_and_evidence_filter`, `research_legal::a_mapping_is_read_by_term_and_claim_
   with_state`, `research_legal::legal_profile_vocabularies_and_mapping_kind_ceiling`,
   `research_profiles::business_profile_enables_market_research_and_experiment_outcome`,
   `research_analysis::analysis_methods_include_the_healthcare_engines_with_numeric_tolerance`
   and `research_pack` (8-pack catalogue). The actions suites (strategy_capability,
   research_analysis_engines, research_mapping, research_pack, research_search, research_tools,
   research_compat, research_governance, registry, parity_http_mcp, process_catalogue) were
   NOT run yet.
5. Not done: `served-spec.lock.json` regeneration (84 R13 + 3 R14 new actions; build the server
   binary through cargo-guard, then `bash scripts/ci/served-spec-lock.sh --binary <path>
   --write`), `python3 -I scripts/ci/walk-grounding-check.py --actions --served
   served-spec.lock.json`, `bash scripts/ci/gate-affected.sh`.

## Next session — deliver the whole research capability in this one worktree

Owner direction: implement everything still unbuilt locally in `.worktrees/research-capability`
(no push, no PR; static gates after each slice; local commit each slice).

### Phase 0 — make the lane green (must finish before new slices)
1. Fix finding 1 (department uniqueness vs research template) with the minimal honest change:
   inspect `seed_research_organisation` in crates/store/src/seed_organisation.rs (department
   upsert) and the org seed loader; prefer reusing an existing department of the same name
   when the tenant already has one, and keep the two-industry expectation in the test only
   where the README requires it. Commit the fix + test.
2. Fix finding 2 (dedupe cluster 42501): align `resolution_resolve_tx` with the append-only
   grants or grant the one lifecycle column the resolution needs; keep the table
   append-only otherwise. Commit.
3. Fix finding 3 (mapping test hang/timeout); commit.
4. Run the full research store suite and the action suites listed in finding 4 (sequential,
   via cargo-guard); fix every red in lane code. Run the org/seed suites (`organisation`,
   `s07_seed`, `seed_organisation_limits`, `process_seed`). Record non-lane reds honestly.
5. Regenerate `served-spec.lock.json` (needs built `conveyor` server binary), add the new
   research/strategy action grants to `docs/evidence/walk-action-map.json`, run
   `walk-grounding-check.py --actions --served served-spec.lock.json`, then
   `bash scripts/ci/gate-affected.sh`. Commit the validation fixes + lock.

### Phase 1 — R15 slices (gap analysis 2026-12-23; all unblocked statically)
- **R15-A kernel correctness** — (a) align seeded profile templates with the output renderer
  (`sections`/`language` in seed_organisation.rs :860-865, :978-987, :1136-1152, :1252-1260 vs
  `headings`/`labels`/`locale` in crates/store/src/research_output.rs:253-275,1176-1193) —
  new profile versions or a renderer accepting both; (b) rights enforcement at read/display/
  export (`research.output_export` crates/actions/src/research.rs:10535, corpus reads) using
  the evidence/source rights snapshots; (c) manifest §4.6 fields (protocol/corpus/profile/
  schema/template versions, source retrieval metadata, prompt/model versions, supersession
  links) in research_analysis.rs:339-358 and research_output.rs:1516-1539; (d) screening
  auto-exclusion policy: bind a locked validation set and enforce thresholds/stopping rule
  (research_screening.rs:1328-1362 is shape-only today).
- **R15-B CS repo evidence** — new composite `research.repo_capture` materialising
  `research.repo_snapshot`/`research.repo_read` (integrations/research_evidence.rs:1019-1092)
  into a hash-pinned `document` + `research_source` + `research_evidence` with commit/blob/
  content-hash locator and rights snapshot; starts under the existing `docs/` allow-list
  (widening that allow-list is an owner/security decision); CS template headings/labels.
- **R15-C AHTAPol depth** — enable the `guideline-intelligence` pack and add a
  `guideline_extraction` schema in the `ahtapol-hta` profile (ordinary guideline sources only;
  canonical recommendations/provisions stay ADR-gated); tie PRISMA identification counts in
  `research.flow` (research_screening.rs:1694-1875) to `research_search_run`; per-role
  sign-off gates for `publication.signoff` at `research.output_publish` (the legal-governance
  sign-off stays behind the vacant seat); bilingual review fields (`languages`,
  translation status) stored and surfaced.
- **R15-D business + legal inside the gate** — append-only brand-fact↔research citation link
  (new migration + validation/read actions, modelled on `strategy_claim_research`); validate
  sources/claims/mappings against the pinned profile's `terminology_bindings.jurisdictions`/
  `authority_types` and make the mapping method/confidence range profile-scoped (today fixed
  0..1, crates/actions/src/research.rs:8204-8235); ordinary (non-canonical) guideline registry
  for legal research.
- **R15-E org + toolkit seed completion** — seed positions/RACI/chain-of-command for the
  research jobs beyond the four existing rows and for AHTAPol research seats (README §4.2
  table); enrich `seed/toolkits/research.json` (descriptions, repo/compat entries) and
  `seed/tool_provenance.json`; the toolkit stays draft (publication needs a deployment live
  probe — blocked here).

### Phase 2 — final local validation and PR readiness
- Static gates after each slice; clippy clean; research suites; org/seed suites; served-spec
  lock regenerated after every action addition; walk grounding `--actions`; gate-affected.sh.
- Still closed by owner/ADR (never implement): canonical regulatory model/actions
  (`research.regulation_lookup`, `research.recommendation_compare`), legal-governance seat
  holder, `apps/scientific` retirement, blog ledger unification, widening the repo `docs/`
  allow-list, toolkit publication.
- Push and the single PR happen only when the owner asks for the deep-validation/PR step.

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
