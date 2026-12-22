# Research capability — next session (long-lift lane)

**Lane:** `lane/research-capability` · **Worktree:** `.worktrees/research-capability` ·
**Design:** `README.md` · **Plan:** `PLAN.md` · **Tracking issue:** #3423.

## Working mode (owner direction, 2026-12-22)

One long-lived worktree shared across sessions and agents. **No push to GitHub** — slices are
committed **locally** on `lane/research-capability`; validation is **static only** (`cargo fmt
--check`, the offline scripts below, no Rust compile). After several sequential sessions the owner
asks for deeper local validation, then for exactly **one** PR for the whole lane.

Static gates after every slice (all offline, no compile):

```bash
cargo fmt --all -- --check
python3 scripts/check-migration-ledger.py --check
python3 scripts/check-registry-invariants.py --root . --check
python3 scripts/check-data-architecture.py --check
python3 scripts/check-data-governance.py --check
python3 -I scripts/check-agent-wiring.py && python3 -I scripts/check-agent-wiring.py --self-test
bash scripts/ci/early-gate.sh
```

`check-data-architecture.py --check` was missing from the R1 list and R1 left it red (three
uncatalogued tables, the `project` unique target); R2 fixed it. Run it every slice: a new table
needs a catalogue entry (table + every column: definition, glossary term, owner, classification,
retention class) and a `CONTEXT_RULES` match; `--write` regenerates the catalogue JSON, the
Markdown section, the ERD and `docs/design/architecture.js` once the authored fields are set.

## Where things stand (2026-12-22, after R4)

- R0 (design + plan) committed on the lane, baseline `origin/main@e14904175c`.
- **R1 implemented on the lane, committed locally:**
  - `migrations/0239_research_profile.sql` — `research_profile`, `research_profile_version`
    (immutable content: runtime UPDATE is column-restricted in `scripts/grants-runtime.sql` to the
    lifecycle columns), `research_profile_pin` (project → pinned version), forced RLS, and
    `project_tenant_id_key UNIQUE (tenant_id, id)` for the composite pin FK. Ledger entry in
    `crates/store/src/migrate.rs`.
  - `crates/store/src/research_profile.rs` + `crates/actions/src/research.rs` — actions
    `research.profile_create|version|activate|get|pin` (re-scope: `profile_pin` was added to the
    plan's four so R1.2's pinned-project acceptance has a typed pin). R1 reused
    `governance:read` / `governance:write`; **R2 moved them to `research:read` / `research:write`.**
  - `seed/organisation.json`: industry `research` (tenant `research`) with 6 departments and 15
    described active jobs; AHTAPol's nine drafts activated with anatomy + five jobs added
    (`research_lead`, `data_extractor`, `appraiser`, `legal_analyst`, `legal_governance_owner`),
    placed: assessment → `research_lead`, `legal_analyst`; evidence → `data_extractor`,
    `appraiser`; guidelines → `legal_governance_owner`; a `positions` section with the vacant
    `legal_governance_owner` seat and its two authority rows (`research.interpretation_accept`,
    `research.regulatory_adr_accept`; decision class `approve`) in both the research industry and
    AHTAPol.
  - `seed_organisation.rs`: seed-owned draft jobs the document now describes are upgraded
    (anatomy + status + one release; a tenant-written anatomy is never overwritten); positions
    seeded vacant (authority rows only when the tenant has a member, recorded as `updated_by`);
    `seed_research_organisation(pool, slug)` installs the same template into any tenant;
    `migrate --research-organisation --tenant <slug>` (apps/server) is the CLI.
  - `seed/catalogue.json`: project type `research` — 9 phases, 5 gates, card types
    `project_start_request_analysis` (entry), `research_spike`, `project_closure` with the
    standard lane matrix.
  - `seed/role-dispositions.json` + `scripts/check-agent-wiring.py` (`RECORDED_COUNTS` now
    bound 16 / governance-only 5 / standby 30; `legal_governance_owner` is governance-only, the
    other 18 new roles standby); `crates/store/tests/seed_organisation_limits.rs` limit count 16 →
    45; `crates/store/tests/organisation.rs` AHTAPol counts rewritten; `s07_seed.rs` entries 67 →
    68.
  - Acceptance tests: `crates/store/tests/research_profile.rs` — `@verify=R1.1`..`R1.4`.
- **R2 implemented on the lane, committed locally, static gates green (owner decisions, 2026-12-22):
  R2 + `research_source` pulled forward; `research:read`/`research:write` scopes introduced now;
  `protocol_lock` is a two-step approval gate:**
  - `migrations/0240_research_protocol_corpus.sql` — `research_source`, `research_protocol`,
    `research_protocol_version` (immutable content, runtime UPDATE only the lock lifecycle columns),
    `research_corpus`, `research_corpus_version` (open → sealed; seal columns updatable once, the
    `research_corpus_version_sealed_immutable` trigger freezes a sealed row),
    `research_corpus_member` (DELETE revoked; the `research_corpus_member_sealed_immutable` trigger
    refuses any write to a sealed version's member), forced RLS on all six,
    `document_tenant_id_key` and `source_tenant_id_key UNIQUE (tenant_id, id)` for the composite
    member FKs. Ledger `(240, "research protocol corpus")`; grants in
    `scripts/grants-runtime.sql` (`research_source` added to the append-only array).
  - `crates/store/src/research_source.rs`, `research_protocol.rs`, `research_corpus.rs`.
  - `crates/actions/src/research.rs` — `research.source_register|get`,
    `research.protocol_create|version|lock|get|list`, `research.corpus_create|add|seal|get`
    (11 new; registry 1205 → 1216, internal 1100 → 1111). `research.protocol_lock` opens (or
    returns the pending) `research.protocol.lock` gate on target `research_protocol_version/<id>`
    with the tenant policy floor as quorum; `apply_research_gate_effect_tx` in
    `crates/actions/src/control/approvals.rs` freezes the version inside `approvals.decide`'s
    transaction (supersedes the prior locked version; `409 approval_stale` if the version changed
    after the request). The gate is human-only in `crates/store/src/approval.rs`
    (`HumanOnlyGate`) and re-checked in the effect.
  - Corpus semantics: a member names at least one of `research_source_id`/`document_id`/`source_id`;
    `seal` pins each member's hash (document `content_hash` → research_source `content_hash` →
    canonical hash of the source identity), records `member_hashes` and the canonical
    `content_hash` of that list, and refuses a document with no content hash
    (`422 corpus_document_without_hash`). A sealed version refuses an explicit add
    (`409 corpus_version_sealed`); an add without a version id opens the next version from the
    sealed member set.
  - Scopes: `Scope::ResearchRead` (open read) + `Scope::ResearchWrite` (member) in
    `crates/proof-core/src/lib.rs` and `crates/actions-derive/src/lib.rs`; `Scope::ALL` 84 → 86
    (`crates/actions/src/spec.rs`, `crates/api/tests/portfolio_roundtrip.rs`).
  - Data architecture: `CONTEXT_RULES` gains `^research_` → `knowledge`; the three R1 tables,
    the six R2 tables and the `project`/`document`/`source` unique-target deltas are catalogued in
    `docs/design/architecture/data-entities.json` (with glossary terms); derived docs regenerated.
  - Acceptance tests: `crates/store/tests/research_protocol.rs` — `@verify=R2.1`..`R2.3` plus
    RLS-forced and human-only gate checks; registered in `crates/store/tests/all.rs`.
- **R3 implemented on the lane, committed locally, static gates green (owner decisions,
  2026-12-22):** the evidence spine — `research_evidence`, `research_observation`,
  `research_claim`, `research_claim_evidence` (`migrations/0241_research_evidence.sql`); store
  modules `research_evidence.rs`, `research_observation.rs`, `research_claim.rs`; fifteen actions
  in `crates/actions/src/research.rs`:
  - `research.evidence_capture|get|list` — the store resolves the pinned content hash from the
    immutable target (document bytes > bibliographic record > passage content > source identity;
    a hashless document is `422 evidence_document_without_hash`) and snapshots the linked research
    source's rights; a locator (text or non-empty selector object) and a target are required.
  - `research.observation_propose|accept|reject|supersede|list` and
    `research.claim_propose|link_evidence|accept|reject|supersede|list|trace`.
  - Acceptance is always a human-only approval gate (`research.observation.accept` /
    `research.claim.accept`, targets `research_observation/<id>` / `research_claim/<id>`);
    supersession is a separate human-only gate (`research.observation.supersede` /
    `research.claim.supersede`, `meta.successor_id` names the accepted correction). All five
    research gates (with `research.protocol.lock`) are in the approval store's human-only list;
    `apply_research_gate_effect_tx` in `control/approvals.rs` dispatches the effects inside
    `approvals.decide`.
  - The interpretation ceiling: effective ceiling = the project's pinned profile version's
    `interpretation_ceiling` (default `machine_proposed`), capped at `machine_proposed` while the
    legal-governance authority seat (the open/active position holding the allowed
    `research.interpretation_accept` row) is vacant. `research.claim_accept` refuses above the
    ceiling (`409 interpretation_ceiling`) and re-checks at decide time; above `machine_proposed`
    the deciding human must be a seated holder (`403 interpretation_authority_required`).
  - Expert assertions: `assertion_basis = 'expert_assertion'` + required `basis_text`; no evidence
    link needed; trace reports `resolvable: false`. `research.claim_trace` walks claim → evidence
    → target → hash plus the reverse claims citing the same evidence, and refuses a non-expert
    claim with no resolvable evidence (`422 claim_unresolved_evidence`).
  - Migration/grants: forced RLS on all four tables; append-only `research_evidence` and
    `research_claim_evidence`; lifecycle-only UPDATE grants plus `research_observation_immutable`
    / `research_claim_immutable` triggers (content frozen; proposed → accepted | rejected,
    accepted → superseded); `research_claim_evidence_frozen` trigger (links attach to a proposed
    claim only); `source_passage_tenant_id_key` for the composite evidence FK. Registry mirrors
    regenerated (1231 actions); data-architecture catalogue + glossary authored for the four
    tables and the `source_passage` constraint delta.
  - Acceptance tests: `crates/store/tests/research_evidence.rs` — `@verify=R3.1`..`R3.4`, plus the
    RLS check; registered in `crates/store/tests/all.rs`.
- **R4 implemented on the lane, committed locally, static gates green (owner scope decisions,
  2026-12-22; "all" extras included):** the PRISMA screening kernel —
  - `migrations/0242_research_screening.sql` — ten tables (`research_screening_policy`,
    `research_screening_assignment`, `research_screening_decision`, `research_screening_conflict`,
    `research_screening_adjudication`, `research_screening_score`, `research_screening_result`,
    `research_dedupe_cluster`, `research_dedupe_member`, `research_dedupe_resolution`); forced
    RLS on all ten; append-only triggers; assignment/conflict rewrite triggers; completion-freeze
    triggers (`refuse_research_screening_after_result`, also covering the dedupe tables). Ledger
    `(242, "research screening")`; grants in `scripts/grants-runtime.sql` (append-only revokes,
    delete revokes on assignment/conflict/policy).
  - `crates/store/src/research_screening.rs` — assignment, decision (seat-held human; machine
    exclude only under an active policy), conflict reconcile/open/consensus, unblinding to a
    non-reviewer seat, adjudication (unblinded seat only, different from every reviewer seat),
    computed PRISMA flow (`flow_tx`), completion pre-check + effect, policy upsert/validate/get,
    proposal-only score.
  - `crates/store/src/research_dedupe.rs` — cluster proposal (≥2 members, unique key/source),
    append-only superseding resolutions (merge names a member survivor; split/no_match name none),
    frozen after completion.
  - `crates/actions/src/research.rs` — fourteen actions: `research.screen_assign`,
    `screen_decide`, `screen_decisions` (blinded read), `screen_conflicts` (blinded),
    `screen_unblind`, `screen_adjudicate`, `flow`, `screen_policy_set`, `screen_policy_get`,
    `screen_complete` (opens the human-only `research.screening.complete` gate on
    `research_protocol_version/<id>`), `screen_score`, `dedupe_cluster`, `dedupe_resolve`,
    `dedupe_list`. `GATE_SCREENING_COMPLETE` added to the approval store's human-only list and
    dispatched in `apply_research_gate_effect_tx` inside `approvals.decide`.
  - Registry mirrors regenerated (1245 actions); data-architecture catalogue + glossary authored
    for the ten tables (330 tables); `crates/store/tests/research_screening.rs`
    `@verify=R4.1`–`R4.4` plus policy/dedupe/score/completion/RLS checks, registered in
    `tests/all.rs`.
  - Re-scope: eleven planned actions + three extras (the owner asked for "all": screen_complete,
    score, dedupe) plus the read/unblind/policy actions = fourteen.
- **Not yet validated (deferred to the deep-validation step, needs a compile):**
  - `served-spec.lock.json` is **stale** — 45 new research actions since R1 (16 R1/R2 + 15 R3 +
    14 R4) change the served OpenAPI. Regenerate with
    `cargo run -p conveyor-server -- --print-openapi --write-lock` before any PR.
  - Run `cargo test -p conveyor-store --test integration research_profile`,
    `research_protocol`, `research_evidence`, `research_screening`, the organisation tests
    (`crates/store/tests/organisation.rs`, `s07_seed.rs`, `seed_organisation_limits.rs`),
    `crates/actions` registry/parity tests, then `bash scripts/ci/gate-affected.sh`.
  - None of the R1–R4 Rust has been compiled. First places to look for type errors:
    `research_screening.rs`, `research_dedupe.rs`, the R4 half of `crates/actions/src/research.rs`,
    the `apply_research_gate_effect_tx` screening arm, and `research_screening.rs` tests.
  - Static review of R1–R3 (2026-12-22) already fixed: None-actor binds violating the lifecycle
    CHECKs in profile activate / protocol lock / corpus seal / observation reject+accept / claim
    reject+accept; observation and claim content hashes now hash the trimmed values stored;
    `proposed_by_kind` and `research_source` field validation added before the INSERT.
- **Deliberately not in R1–R3:** RACI `A` over the research-governance department, the
  `governance_body` + standing `meeting_type` (design §4.2); retiring `apps/scientific` evidence
  review; `research_source` dedupe (`research.source_resolve`, R8); screening (R4); the mapping
  claim relation vocabulary (`research.mapping_propose|accept`, R7).

## First steps

1. Read `README.md` and `PLAN.md`; `git status` in the worktree (expect a clean tree at the R4
   commit).
2. Start **R5 — analysis and manifest** (PLAN.md § R5):
   - Migration `0243_research_analysis.sql`: `research_analysis_spec` (input ids, method,
     estimand, parameters, canonical hash) and `research_analysis_run` (spec, executor/tool
     calls, engine/version/seed/tolerances, result document/artefact id, manifest jsonb);
     forced RLS; immutable spec content (a change is a new spec); append-only runs.
   - Actions: `research.analysis_spec`, `research.analysis_run`, `research.analysis_get`,
     `research.manifest_build`, `research.snapshot_verify`; `analysis_run` composes the existing
     `scientific_stats.*` / `scientific_formal.*` / `lean4.*` tools through the broker and pins
     the hash of the result document; the manifest records input/parameter hashes, engine version,
     seed, tolerances, tool/prompt versions and rights/approvals.
   - `@verify=R5.1`..`R5.3` in `crates/store/tests/research_analysis.rs`; catalogue entries; the
     static gates above; a local commit on `lane/research-capability` (`git commit -s`; no push).
3. After each slice: the static gates above, then a local commit.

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
- No human approval, owner, or ADR signature is ever written by a session.
