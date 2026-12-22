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

## Where things stand (2026-12-22, after R2)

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
- **Not yet validated (deferred to the deep-validation step, needs a compile):**
  - `served-spec.lock.json` is **stale** — 16 new research actions change the served OpenAPI.
    Regenerate with `cargo run -p conveyor-server -- --print-openapi --write-lock` before any PR.
  - Run `cargo test -p conveyor-store --test integration research_profile` and `research_protocol`,
    the organisation tests (`crates/store/tests/organisation.rs`, `s07_seed.rs`,
    `seed_organisation_limits.rs`), `crates/actions` registry/parity tests, then
    `bash scripts/ci/gate-affected.sh`.
  - The R2 Rust has never been compiled: `research_source.rs`, `research_protocol.rs`,
    `research_corpus.rs`, the R2 half of `crates/actions/src/research.rs`,
    `apply_research_gate_effect_tx` in `control/approvals.rs`, and
    `crates/store/tests/research_protocol.rs` are the first places to look for type errors.
- **Deliberately not in R1/R2:** RACI `A` over the research-governance department, the
  `governance_body` + standing `meeting_type` (design §4.2); retiring `apps/scientific` evidence
  review; `research_source` dedupe (`research.source_resolve`, R8).

## First steps

1. Read `README.md` and `PLAN.md`; `git status` in the worktree (expect a clean tree at the R2
   commit).
2. Start **R3 — evidence spine** (PLAN.md § R3), minus what R2 pulled forward:
   - Migration `0241_research_evidence.sql`: `research_evidence`, `research_observation`,
     `research_claim`, `research_claim_evidence`; forced RLS; append-only accepted rows.
     (`research_source` already exists — do not recreate it; `research.source_register|get`
     already exist.)
   - Actions: `research.evidence_capture|get|list`, `research.observation_propose|accept|reject|list`,
     `research.claim_propose|link_evidence|accept|list|trace`; `research.claim_accept` enforces the
     interpretation ceiling (`409 interpretation_ceiling` while the legal-governance seat is
     vacant) and is an approval gate like `research.protocol.lock`.
   - `@verify=R3.1`..`R3.4` in `crates/store/tests/research_evidence.rs`; catalogue entries; the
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
