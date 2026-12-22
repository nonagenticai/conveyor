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
python3 -I scripts/check-agent-wiring.py && python3 -I scripts/check-agent-wiring.py --self-test
bash scripts/ci/early-gate.sh
```

## Where things stand (2026-12-22, after R1)

- R0 (design + plan) committed on the lane, baseline `origin/main@e14904175c`.
- **R1 implemented on the lane, committed locally, static gates green:**
  - `migrations/0239_research_profile.sql` — `research_profile`, `research_profile_version`
    (immutable content: runtime UPDATE is column-restricted in `scripts/grants-runtime.sql` to the
    lifecycle columns), `research_profile_pin` (project → pinned version), forced RLS, and
    `project_tenant_id_key UNIQUE (tenant_id, id)` for the composite pin FK. Ledger entry in
    `crates/store/src/migrate.rs`.
  - `crates/store/src/research_profile.rs` + `crates/actions/src/research.rs` — actions
    `research.profile_create|version|activate|get|pin` (re-scope: `profile_pin` was added to the
    plan's four so R1.2's pinned-project acceptance has a typed pin). Scopes reuse
    `governance:read` / `governance:write`; a dedicated `research:*` scope is deferred (it ripples
    proof-core, the derive table and the proofs).
  - Registry mirrors regenerated statically by `check-registry-invariants.py --write`
    (`registry.rs`, api count, parity samples, `docs/design/data/actions.json`).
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
  - Acceptance tests: `crates/store/tests/research_profile.rs` — `@verify=R1.1`..`R1.4` (seed
    idempotent + installable; profile immutability + pin reproducibility + cross-tenant RLS;
    project type phases/gates; vacant seat → `Vacant`).
- **Not yet validated (deferred to the deep-validation step, needs a compile):**
  - `served-spec.lock.json` is **stale** — five new actions change the served OpenAPI. Regenerate
    with `cargo run -p conveyor-server -- --print-openapi --write-lock` (the `conveyor-server`
    binary's lock flags) before any PR.
  - Run `cargo test -p conveyor-store --test integration research_profile`, the organisation
    tests (`crates/store/tests/organisation.rs`, `s07_seed.rs`, `seed_organisation_limits.rs`),
    `crates/actions` registry/parity tests, then `bash scripts/ci/gate-affected.sh`.
- **Deliberately not in R1:** RACI `A` over the research-governance department, the
  `governance_body` + standing `meeting_type` (design §4.2) — they need the governance-body seed
  model and belong with the research-governance slice; a `research:*` scope; retiring
  `apps/scientific` evidence review.

## First steps

1. Read `README.md` and `PLAN.md`; `git status` in the worktree (expect a clean tree at the R1
   commit).
2. Start **R2 — protocol and corpus** (PLAN.md § R2): migration `0240_research_protocol.sql`
   (`research_protocol`, `research_protocol_version`, `research_corpus`,
   `research_corpus_member`), store `crates/store/src/research_protocol.rs`, actions
   `research.protocol_create|version|lock|get|list`, `research.corpus_create|add|seal|get`,
   `@verify=R2.1`..`R2.3`. Protocol `lock` is a gate (approval) and freezes the version; a sealed
   corpus pins its member content hashes; forced RLS + cross-tenant refusal.
3. After each slice: the static gates above, then a local commit on `lane/research-capability`
   (`git commit -s`; no push).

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
