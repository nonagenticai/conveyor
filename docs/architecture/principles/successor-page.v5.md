# Architecture principles — PF-1 v5 (AP-01…AP-33)

## Principles

The governed architecture-principles catalogue is **PF-1 v5**, `architecture_artifact(type='principles_catalog')` `01a29265-dc42-7a32-9421-fda93f18518e` (artifact_version 1, row version 2, approved 2026-12-20; adoption date 2026-12-19), project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f`, phase preliminary, plateau psa. It supersedes v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` without editing v4. The catalogue carries 33 entries in one `AP-01…AP-33` sequence: 20 core principles (`AP-01…AP-10` system invariants, `AP-11…AP-20` architecture principles) and 13 data principles (`AP-21…AP-33`). The committed hash-bound snapshot is `docs/architecture/principles/catalogue.v5.json` (sha256 `5485c819885e409d3d5117451fd40bcd5a875b9794d7bb33d114752df98651a0`); `docs/SPEC_V2.md` §3 is its checked projection and the retired ids resolve through the crosswalk recorded in §15.1 (D100) and in the snapshot.

Each entry below carries the v5 catalogue fields: uid, category, statement, rationale, implications, enforcement, derivation and realization.

### AP-01 — Decision ladder

- **Entry uid:** `01a29265-dc7a-7d71-873b-baf82b5c2f69`
- **Category:** system_invariant
- **Statement:** Rule → laya → generation → human: an LLM never selects, routes, classifies or approves.
- **Rationale:** Safety and auditability come from deterministic rule and cheapest-correct laya before generation; a model cannot be accountable or bounded as a decider.
- **Implications:** Every path declares rule → laya → generation → human; generation results have no route to a state transition; model choice/routing is deterministic config; outputs are drafts behind a gate.
- **Enforcement:** Decision ladder §7; no path from a generation result to a state transition; D30. Existing. Catalogue citation check NEW.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `docs/SPEC_V2.md` — §7 decision ladder and D30
  - `crates/actions/src/eval` — generation and evaluation instruments behind the decision ladder

### AP-02 — Card, action and evidence

- **Entry uid:** `01a29265-dc97-7bba-b273-1a43e8e7318c`
- **Category:** system_invariant
- **Statement:** No work without a card; no transition without an action; no completion without evidence.
- **Rationale:** Work is accountable only with an owner, a state machine and a proof; handoffs without rows cannot be audited or resumed.
- **Implications:** Card is the only work unit; `card_type.definition` declares acceptance; every transition is a typed action; completion refuses without evidence; runs/approvals are rows.
- **Enforcement:** Domain layer; `card_type.definition` acceptance; `run`/`approval` rows. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions; B6 (GO-12) — Predictable delivery
- **Realization:**
  - `crates/actions/src/programme.rs` — programme gates and card/run/approval primitives
  - `crates/actions/tests/authoring_standard.rs` — completion evidence refused without proof

### AP-03 — Independent approval (dual control)

- **Entry uid:** `01a29265-dcb1-7cf4-845e-3fc534b104bc`
- **Category:** system_invariant
- **Statement:** The executor never approves its own work; dual control applies to every gate, with D77's sole-holder exception recorded on the decision.
- **Rationale:** A gate the author can approve cannot refuse; approver independence is what makes a gate evidence of a decision.
- **Implications:** Approver ≠ assignee/executor; `decided_by_kind`; dual control on gates; sole active-human tenant may record `self_approval=allowed` on a governance gate via `sole_holder_waiver`; destructive floor untouched.
- **Enforcement:** Dual control; `decided_by_kind`; `crates/actions/tests/approval_policies.rs` (`allowed_self_approval_cannot_be_stored`); D77; `architecture_phase_review.rs`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/actions/tests/approval_policies.rs` — allowed self-approval cannot be stored
  - `docs/SPEC_V2.md` — §5.4 gates and D77 sole-holder waiver

### AP-04 — Measurement before adoption

- **Entry uid:** `01a29265-dccb-7723-aeeb-e7473b598161`
- **Category:** system_invariant
- **Statement:** A change to a procedure, prompt, job or code path needs a frozen instrument, a version pin and a noise band before adoption.
- **Rationale:** Trust comes from instruments, not confidence; an unmeasured change is a preference and a moving baseline makes improvement unfalsifiable.
- **Implications:** Eval/benchmark version pin, held-out case, noise band and sign-off for each config subject (procedure, prompt, job, role, code); baselines recorded before transitions; adoption is dated.
- **Enforcement:** Eval/benchmark version pin; sign-offs; noise band; C1/GO-06. Instruments existing; standing measurement instrument gap (parallel track).
- **Derivation:** B1 (GO-01) — Auditable decisions; B6 (GO-12) — Predictable delivery
- **Realization:**
  - `crates/actions/src/eval` — eval and benchmark instruments
  - `docs/SPEC_V2.md` — §7 and D85–D86 configuration evaluation

### AP-05 — Meta-jobs are ordinary jobs

- **Entry uid:** `01a29265-dce5-7992-8e9c-4a8aecbc6fe3`
- **Category:** system_invariant
- **Statement:** PM, coach, kata, development and operations use the same catalogue, card, run and approval primitives; no role is hard-coded.
- **Rationale:** Meta-jobs are not privileged; special-casing creates hidden paths outside gates and a second workflow engine.
- **Implications:** Every role is a `job_key`; meta-work uses the same catalogue/card/run/approval/evidence; new meta-role is a job definition, not a code path.
- **Enforcement:** No hard-coded role logic; every role a `job_key`; seed job catalogue; T3–T7. Existing.
- **Derivation:** B5 (GO-02) — One model; B2 (GO-07) — Less bespoke tooling
- **Realization:**
  - `seed/organisation.json` — seeded jobs and roles
  - `crates/store/src/seed_organisation.rs` — seeded organisation catalogue

### AP-06 — Builds itself under its own gates

- **Entry uid:** `01a29265-dcff-7186-ab82-6b6691706826`
- **Category:** system_invariant
- **Statement:** Development projects change conveyor and dependency repos through the same lane, PR, CI, review, merge and deploy gates.
- **Rationale:** A privileged self-development bypass makes the process theatre and lets the system alter its own gates undetected.
- **Implications:** D34 guardrails; development projects use standard lanes/gates; they cannot weaken their own gates; merge/deploy gates apply.
- **Enforcement:** D34 guardrails; merge/deploy gates; T6 closed; conveyor hooks/CI. Existing.
- **Derivation:** B3 (GO-05) — Self-development
- **Realization:**
  - `docs/SPEC_V2.md` — D34 self-development and merge/deploy gates
  - `scripts/ci/early-gate.sh` — the repository's own offline gate

### AP-07 — Fail closed on missing configuration

- **Entry uid:** `01a29265-dd18-7ef1-9306-d5f82b519b40`
- **Category:** system_invariant
- **Statement:** An unresolved binding, pack, prompt source or tool refuses before the first model call or action, naming what is missing.
- **Rationale:** Proceeding on missing config produces an unattributable outcome and silently bypasses policy; failing closed turns misconfiguration into an auditable refusal.
- **Implications:** `409 *_not_ready` with `blocking[]` before first model call/action; no defaulting or guessing bindings; required config resolved and checked at the boundary.
- **Enforcement:** `409 *_not_ready` with `blocking[]`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/actions/src/invoke.rs` — action boundary and refusal envelope
  - `docs/SPEC_V2.md` — 409_not_ready refusal vocabulary

### AP-08 — Model calls ledgered and budgeted

- **Entry uid:** `01a29265-dd33-764d-be82-eeda21195260`
- **Category:** system_invariant
- **Statement:** Every inference call writes an `inference_call` row and is bounded by a per-run and per-tenant budget.
- **Rationale:** An unledgered call is unbounded cost and untraceable output; ledger and budget are the floor for cost control and reproducibility.
- **Implications:** `inference_call` per call; per-run/per-tenant budgets; refusal on exhaustion (verify `budget_exceeded` at HEAD); cost derived, not stored.
- **Enforcement:** `inference_call`; per-run/per-tenant budgets; §7.5. Existing; verify budget refusal at HEAD.
- **Derivation:** B1 (GO-01) — Auditable decisions; B6 (GO-12) — Predictable delivery
- **Realization:**
  - `migrations/0024_s16_inference_audit.sql` — inference_call ledger table
  - `docs/SPEC_V2.md` — §7.5 inference ledger and budgets

### AP-09 — No speculative aggregates

- **Entry uid:** `01a29265-dd4c-7cba-9a8d-050dda40eb46`
- **Category:** system_invariant
- **Statement:** A table or aggregate exists only when a named procedure uses it and a metric reads it; zero-use is retired.
- **Rationale:** Speculative storage is drift and cost without a reader; a table nobody reads becomes an unvalidated shadow truth.
- **Implications:** Design review for new tables; D40; usage measured after one programme cycle; `tools.usage` zero-use report; retire or justify zero-use.
- **Enforcement:** Design review; D40; `crates/actions/src/toolkits/usage.rs` zero-use report. Existing.
- **Derivation:** B2 (GO-07) — Less bespoke tooling; B6 (GO-12) — Predictable delivery
- **Realization:**
  - `crates/actions/src/toolkits/usage.rs` — zero-use usage report
  - `docs/SPEC_V2.md` — D40 lean governance

### AP-10 — Tenant configuration over code

- **Entry uid:** `01a29265-dd66-7c04-986a-26ca25544f20`
- **Category:** system_invariant
- **Statement:** Every policy, threshold, limit, gate condition and approval kind is a versioned tenant-scoped row with a platform default; code implements mechanisms, never policy values.
- **Rationale:** Policy differs per tenant and changes without a deploy; a hard-coded threshold cannot be evidenced, versioned or gated.
- **Implications:** `*_policy`/`*_config` rows with platform defaults; policy change is itself a gate; hard-coded policy value is a review finding; tenant override versioned.
- **Enforcement:** `*_policy`/`*_config` rows; policy-change gate; `approval_policies.rs`; review finding. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/actions/tests/approval_policies.rs` — tenant-scoped approval policy rows
  - `docs/SPEC_V2.md` — D50 tenant configuration over code

### AP-11 — One record per fact; one model, store, registry

- **Entry uid:** `01a29265-dd80-76fb-a7ee-c5b9ffbb7477`
- **Category:** architecture_principle
- **Statement:** No concept is stored in two systems; the programme is rows in one Postgres database through one action registry, one table and one set of actions per concept.
- **Rationale:** A second store is a second truth that diverges silently; one registry makes permission, audit and replay uniform; pinned references join systems.
- **Implications:** Systems join by pinned reference; new capability = table + actions here, not a new service; no private file/cache as truth; ownership matrix §10.1; registry exact set asserted.
- **Enforcement:** Ownership matrix §10.1; contract test per seam; `crates/actions/src/lib.rs`; `migrations/*.sql`; registry tests. Existing.
- **Derivation:** B5 (GO-02) — One model; B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/actions/src/lib.rs` — one action registry
  - `migrations/0001_platform.sql` — one record database schema

### AP-12 — Every mutation is an action

- **Entry uid:** `01a29265-dd9a-7168-b706-1b9e50b938ac`
- **Category:** architecture_principle
- **Statement:** Every write goes through an action with scope, tenant, precondition and event; no handler, UI or script writes SQL.
- **Rationale:** RFC 9457 errors, `If-Match`/`_version`, revision history and audit hang off the action envelope; direct SQL escapes all of them.
- **Implications:** New write = action with schema, scope and test; read-only probe = `BEGIN READ ONLY`; committed action dump matches registry; no direct SQL from handlers/UI/scripts.
- **Enforcement:** `crates/actions/src/invoke.rs`; `committed_action_dump_matches_the_registry`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions; B5 (GO-02) — One model
- **Realization:**
  - `crates/actions/src/invoke.rs` — action dispatch, precondition and RFC 9457 errors
  - `crates/actions/tests/registry.rs` — committed action registry equality

### AP-13 — Structural tenant isolation

- **Entry uid:** `01a29265-ddb4-7ead-ba1c-0d23cbe8e607`
- **Category:** architecture_principle
- **Statement:** Every tenant-owned table enables and forces row-level security; every query runs under the tenant scope, and a cross-tenant id resolves to 404.
- **Rationale:** A filtered query is one forgotten predicate from a leak; the transaction-local tenant GUC through `begin_scoped` is the only scope path.
- **Implications:** RLS ENABLE+FORCE + `tenant_isolation` policy in the table's own migration; foreign-tenant id → 404 not write; session GUC through pooler forbidden; `tenancy_allowlist` for deliberate globals with reason.
- **Enforcement:** `crates/store/src/scope.rs`; RLS in every migration; `a_foreign_tenant_parent_id_resolves_to_404_never_to_a_write`; `scripts/check-data-architecture.py --check`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/store/src/scope.rs` — scoped transaction and tenant GUC
  - `scripts/check-data-architecture.py` — RLS and tenancy allowlist check

### AP-14 — Publication is a decision

- **Entry uid:** `01a29265-ddce-7b4d-9e87-0f7f40b707d6`
- **Category:** architecture_principle
- **Statement:** A row is public only when an admin's publish decision makes it public; author writes never publish and author markup is never executable.
- **Rationale:** Publication is an approval; self-publication bypasses dual control, and executable markup lets content cross into code.
- **Implications:** `documents.publish` is the only action moving the public bit; renderer neutralises raw HTML; public surfaces filter on public bit and tenant; preview uses the same renderer.
- **Enforcement:** `crates/actions/src/documents/revisions.rs`; `crates/render/src/markdown.rs`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/actions/src/documents/revisions.rs` — documents.publish is the only publish mover
  - `crates/render/src/markdown.rs` — renderer neutralises raw HTML

### AP-15 — Versioned, attributable, reversible outputs

- **Entry uid:** `01a29265-dde8-7efa-b0c3-4e5a99d9eb35`
- **Category:** architecture_principle
- **Statement:** Every text output carries author, content hash and revision history; every edit is versioned and restore copies a version forward.
- **Rationale:** An output a reviewer cannot trace to author, version and evidence is not auditable; deletion without history destroys the record.
- **Implications:** Work-product aggregates reuse the document model or carry same provenance; deletion is a tombstone; history append-only; restore copies a version forward.
- **Enforcement:** `migrations/0042_document_workflow.sql`; `crates/store/src/document.rs`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `migrations/0042_document_workflow.sql` — document workflow and revision schema
  - `crates/store/src/document.rs` — versioned document store

### AP-16 — Programme truth is computed

- **Entry uid:** `01a29265-de02-7c1c-b082-d09f6502abb3`
- **Category:** architecture_principle
- **Statement:** Project status, units, dependencies and expected outputs come from measured sources and are regenerated by scripts, never hand-written.
- **Rationale:** Hand-written status rots first; computed truth with `--check` keeps seed, coverage and published checklist in agreement.
- **Implications:** New programme fact gets a generator and `--check`; a document may explain truth but not be its only home; the checklist derives from the standard.
- **Enforcement:** `scripts/build-coverage.py --check`; `crates/store/src/seed_programme.rs`; `scripts/audit-programme-conformance.py`; `scripts/check-output-standard.py`. Existing; `scripts/build-programme-seed.py` retired by design (not restored).
- **Derivation:** B6 (GO-12) — Predictable delivery
- **Realization:**
  - `scripts/build-coverage.py` — computed coverage truth with --check
  - `crates/store/src/seed_programme.rs` — programme seed store
  - `scripts/generate-standards.py` — programme conformance check

### AP-17 — Gates refuse

- **Entry uid:** `01a29265-de1c-76b0-9fd4-ad1a6cecdcb6`
- **Category:** architecture_principle
- **Statement:** A quality gate is a refusal with an actionable reason, exercised by a test that proves the refusal; a gate that never refused in a full cycle is broken.
- **Rationale:** A gate that cannot refuse is decoration; publish and dependency gates exist because a publish without evidence happened.
- **Implications:** Gate names what is missing and the next step; refusal has a test proving it at the caller boundary; refusal counts tracked per cycle.
- **Enforcement:** `crates/actions/tests/authoring_standard.rs`; `crates/actions/src/programme.rs` (`409 blocked_by`). Existing; refusal-rate instrument NEW.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/actions/tests/authoring_standard.rs` — authoring standard refusal tests
  - `crates/actions/src/programme.rs` — programme gates refusing with blocked_by

### AP-18 — Typed dependencies, explicit gates

- **Entry uid:** `01a29265-de39-7705-8c35-e82512ae9ac1`
- **Category:** architecture_principle
- **Statement:** A project dependency is typed and the programme gate enforces its blocking kind; a tranche review is a programme decision on evidence.
- **Rationale:** Untyped coupling hides the order the programme needs and lets a blocked dependency be silently ignored.
- **Implications:** Inception names dependencies and contract; dependency kind enforced by the gate; deviation is a decision record; tranche review decides on evidence.
- **Enforcement:** `migrations/0044_plan_spine.sql`; `crates/actions/tests/plan_spine.rs`. Existing.
- **Derivation:** B6 (GO-12) — Predictable delivery
- **Realization:**
  - `migrations/0044_plan_spine.sql` — typed project dependency and gate schema
  - `crates/actions/tests/plan_spine.rs` — plan spine dependency tests

### AP-19 — Secrets never leave their boundary

- **Entry uid:** `01a29265-de53-708d-a79d-0b9d6808a967`
- **Category:** architecture_principle
- **Statement:** A secret is write-only: no action returns its value, and no secret, token or private host enters the public repository or a published output.
- **Rationale:** The repository and design pack are public, so a leak is permanent; the secret aggregate stores only sealed form.
- **Implications:** Credentials referenced, never printed; secret write-only; public output/snapshot scanned before publication; no private host in public docs.
- **Enforcement:** `crates/actions/src/documents/secrets.rs`; `scripts/ci/no-private-refs.sh`. Existing.
- **Derivation:** B4 (GO-11) — Public collaboration
- **Realization:**
  - `crates/actions/src/documents/secrets.rs` — write-only secret store
  - `scripts/ci/no-private-refs.sh` — public repository private-reference scan

### AP-20 — One deployable service per concept

- **Entry uid:** `01a29265-de6d-721a-9722-a00cad3c3ff2`
- **Category:** architecture_principle
- **Statement:** A service the organisation depends on is this workspace's own code or an absorbed, contract-tested module behind an action; a second deployment of the same concept is retired.
- **Rationale:** ADR 0005 fixes the absorption sequence; the public repo cannot depend on a private host, and two deployments of one concept drift.
- **Implications:** New integration adds an action + client here; retired-service data migrated, not forked; one service = one database = one user; no second deployment of a concept.
- **Enforcement:** `docs/decisions/0005-absorption-sequence-and-repo-scope.md`; `crates/actions/src/ops/`. Existing.
- **Derivation:** B2 (GO-07) — Less bespoke tooling
- **Realization:**
  - `docs/decisions/0005-absorption-sequence-and-repo-scope.md` — absorption sequence and repo scope
  - `crates/actions/src/ops` — absorbed operations modules behind actions

### AP-21 — One record database, born-locked

- **Entry uid:** `01a29265-de86-7a67-bc19-f5a062044347`
- **Category:** data_principle
- **Statement:** Every service owns exactly one database and one user; exchange is by typed action, not by join.
- **Rationale:** A shared database couples services' failure and access; separate credentials and born-locked grants make cross-service access impossible.
- **Implications:** One service = one database = one user; a delivery service never reuses another's credentials and never queries another's tables; exchange is by typed action, not by join.
- **Enforcement:** Born-locked database provision (CONNECT revoked from PUBLIC); ownership matrix §10.1; contract test per seam. Existing.
- **Derivation:** B5 (GO-02) — One model
- **Realization:**
  - `scripts/check-data-architecture.py` — catalogue and external-store boundary check
  - `docs/design/architecture/data-architecture.md` — Phase C data architecture §2

### AP-22 — Tenant isolation is a database policy

- **Entry uid:** `01a29265-dea0-7fed-ad67-942f6321bbd1`
- **Category:** data_principle
- **Statement:** Every tenant-scoped table enables and forces row-level security with a `tenant_isolation` policy keyed on `app_current_tenant()`; a table without a tenant column is a deliberate global named in the catalogue's `tenancy_allowlist` with its reason.
- **Rationale:** A filtered query is one forgotten predicate from a leak; the database itself must refuse another tenant's rows.
- **Implications:** RLS ENABLE and FORCE with a `tenant_isolation` policy in the table's own migration; a table without a tenant column is named in `tenancy_allowlist` with its reason; the gate refuses an un-explained table.
- **Enforcement:** `crates/store/src/scope.rs`; RLS ENABLE and FORCE with `tenant_isolation` in every tenant-scoped migration; `scripts/check-data-architecture.py --check` tenancy allowlist. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/store/src/scope.rs` — transaction-local tenant scope
  - `scripts/check-data-architecture.py` — RLS and tenancy allowlist check

### AP-23 — Identity and concurrency are explicit

- **Entry uid:** `01a29265-debb-70ae-8afa-fd57b3b97738`
- **Category:** data_principle
- **Statement:** Rows carry `uuidv7()` primary keys, natural keys where the domain has one, and a `version` column on mutable aggregates for `If-Match`; an append-only fact carries `created_at` and no `version`.
- **Rationale:** Atomic, ordered identity and an explicit concurrency token make concurrent writes safe and evidence reproducible.
- **Implications:** `uuidv7()` primary keys; natural keys (`tenant.slug`, `project.key`, `programme.key`); a `version` column on mutable aggregates; append-only facts carry `created_at` and no `version`.
- **Enforcement:** `scripts/check-data-architecture.py --check` derives primary keys and columns; `If-Match` version checks in the action envelope. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `scripts/check-data-architecture.py` — derived key and column check
  - `docs/design/architecture/data-entities.json` — catalogue of primary keys and version columns

### AP-24 — The outbox is the only fan-out source

- **Entry uid:** `01a29265-ded5-7594-bfb2-f3588c4c0335`
- **Category:** data_principle
- **Statement:** `event` is the transactional outbox: a state change and its event commit together, and every consumer reads the outbox rather than another domain's tables.
- **Rationale:** Fan-out directly from domain tables couples consumers to internals and loses events on rollback.
- **Implications:** A state change and its event commit in one transaction; every consumer reads the outbox rather than another domain's tables.
- **Enforcement:** `crates/store/src/outbox.rs`; `migrations/0001_platform.sql` `event` table; consumers read through typed actions. Existing.
- **Derivation:** B5 (GO-02) — One model
- **Realization:**
  - `crates/store/src/outbox.rs` — transactional outbox writer
  - `migrations/0001_platform.sql` — event outbox table

### AP-25 — Append-only facts vs mutable aggregates

- **Entry uid:** `01a29265-deee-7cd3-9c15-25179ff8e494`
- **Category:** data_principle
- **Statement:** Every table declares its `lifecycle_class` (`append-only`, `mutable`, `soft-delete`, `configuration`), and the catalogue check verifies the declaration against the derived columns: append-only carries no `updated_at` or `deleted_at` without an authored exception and reason, soft-delete carries `deleted_at`, and mutable or configuration carries no `deleted_at`.
- **Rationale:** Lifecycle policy that is only implied drifts: an immutable ledger can gain `updated_at`, or a soft-delete table lose `deleted_at`, silently.
- **Implications:** Each table's `lifecycle_class` is declared in the catalogue and verified against the columns; the grant-enforced ledgers carry an authored exception and reason.
- **Enforcement:** `scripts/check-data-architecture.py --check` lifecycle check; `docs/design/architecture/data-entities.json` `lifecycle_class`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `scripts/check-data-architecture.py` — lifecycle class verification
  - `docs/design/architecture/data-entities.json` — declared lifecycle classes

### AP-26 — Generated artefacts are never hand-edited

- **Entry uid:** `01a29265-df08-7593-b010-b18066b9fc40`
- **Category:** data_principle
- **Statement:** Generated artefacts — the physical catalogue, the canonical ERD and the published design snapshot — are written only by their generator; a hand edit fails the check.
- **Rationale:** A hand edit makes the published artefact diverge from its source while looking authoritative.
- **Implications:** The physical catalogue section and `diagrams/er-canonical.mmd` are written by `--write`; a hand edit fails `--check`; the published design snapshot is written only by the publisher.
- **Enforcement:** `scripts/check-data-architecture.py --write` and `--check`; `scripts/ci/build-design-pack.sh`; the publisher only writes the snapshot. Existing.
- **Derivation:** B6 (GO-12) — Predictable delivery
- **Realization:**
  - `scripts/check-data-architecture.py` — generated catalogue write/check
  - `scripts/ci/build-design-pack.sh` — design-pack generator

### AP-27 — Metadata is data, generated and annotated

- **Entry uid:** `01a29265-df22-7288-a84c-1f4fa5563851`
- **Category:** data_principle
- **Statement:** The catalogue derives the physical facts from the migrations and authors only what SQL cannot say; a field is described before it can be used: a column with no definition, owner and classification is a gate failure, not an omission.
- **Rationale:** Metadata that lives only in prose is stale; the catalogue must derive the physical facts and hold the authored meaning beside them.
- **Implications:** The catalogue derives tables and columns from the migrations; the column dictionary, glossary, owner and classification are authored and checked; an undescribed column refuses.
- **Enforcement:** `scripts/check-data-architecture.py --check`; `docs/design/architecture/data-entities.json` (`data-entities/v2`) column dictionary and glossary. Existing.
- **Derivation:** B2 (GO-07) — Less bespoke tooling
- **Realization:**
  - `scripts/check-data-architecture.py` — column dictionary and glossary check
  - `docs/design/architecture/data-entities.json` — data-entities/v2 column catalogue

### AP-28 — Lineage is a derived read model

- **Entry uid:** `01a29265-df3c-7657-aedb-7d072cfa7747`
- **Category:** data_principle
- **Statement:** Lineage edges are computed from recorded ledgers, stored references, hashes and declared schema or model links; the record does not add a write path only to please a lineage graph.
- **Rationale:** A second lineage history duplicates the record and drifts from the ledgers that evidence the work.
- **Implications:** Lineage edges come from recorded ledgers, stored references, hashes and declared schema/model links; no lineage-only write path is added.
- **Enforcement:** `crates/store/src/trace_link.rs`; `docs/design/architecture/data-lineage-gaps.json`; lineage read model over recorded ledgers. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `crates/store/src/trace_link.rs` — typed trace links over recorded rows
  - `docs/design/architecture/data-lineage-gaps.json` — measured lineage gaps

### AP-29 — Governance is rows

- **Entry uid:** `01a29265-df56-7f6d-b841-ff60a087a967`
- **Category:** data_principle
- **Statement:** Owner, steward, classification, retention class, quality rule and threshold are rows or catalogue fields with an evidence gate; measures are computed at read time from rows (D37), never stored as opinions.
- **Rationale:** Governance held only in a document cannot be queried, gated or evidenced; computed measures cannot drift.
- **Implications:** Owner, steward, classification, retention class, quality rule and threshold are rows or catalogue fields with an evidence gate; measures are computed at read time from rows.
- **Enforcement:** `scripts/check-data-governance.py --check`; `docs/design/architecture/data-governance.json`. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `docs/design/architecture/data-entities.json` — data-governance row check
  - `docs/design/architecture/data-governance.json` — governance catalogue rows

### AP-30 — Master data once

- **Entry uid:** `01a29265-df72-749e-aa51-f34a47fd9dac`
- **Category:** data_principle
- **Statement:** Every master fact has one canonical key and one system of record; a cross-system identity is a pinned crosswalk entry, and the record never copies another system's row to resolve identity.
- **Rationale:** Two canonical records for one master fact diverge; a copy cannot tell which side changed.
- **Implications:** Every master fact has one canonical key and one system of record; a cross-system identity is a pinned crosswalk entry; the record never copies another system's row.
- **Enforcement:** `docs/design/architecture/master-data.json`; ownership matrix §10.1; pinned crosswalk. Existing.
- **Derivation:** B5 (GO-02) — One model
- **Realization:**
  - `docs/design/architecture/master-data.json` — master entity register and identity crosswalk
  - `docs/design/architecture/data-architecture.md` — §3.2 domain map and ownership registry

### AP-31 — Lifecycle is declared and verified

- **Entry uid:** `01a29265-df8d-704d-a934-e7467cfcf90f`
- **Category:** data_principle
- **Statement:** Append-only facts, mutable aggregates, soft-delete rows and retention classes are declared; the catalogue check verifies the declaration against the columns; retention is a policy with an enforcing test, not a constant in a prune function.
- **Rationale:** An undeclared lifecycle cannot be tested, and a retention constant hides policy in code.
- **Implications:** Each table declares its lifecycle class and retention class; the catalogue check verifies the declaration against the columns; retention is enforced by a policy and a test.
- **Enforcement:** `scripts/check-data-architecture.py --check`; retention policy with enforcing test. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `scripts/check-data-architecture.py` — lifecycle and retention declaration check
  - `docs/design/architecture/data-entities.json` — declared lifecycle and retention classes

### AP-32 — Dissemination is evidenced

- **Entry uid:** `01a29265-dfa7-7844-957a-c2b97ffa500a`
- **Category:** data_principle
- **Statement:** Every served page or published output carries a recorded reference (id, hash, version) to the document rows and record rows it was produced from.
- **Rationale:** A served output without its row references cannot be audited or reproduced after the source changes.
- **Implications:** Every served page or published output carries a recorded reference (id, hash, version) to the document and record rows it was produced from.
- **Enforcement:** `scripts/ci/build-design-pack.sh`; `docs/design/architecture/data-entities.json` served record and page provenance. Existing.
- **Derivation:** B1 (GO-01) — Auditable decisions
- **Realization:**
  - `scripts/ci/build-design-pack.sh` — served design-pack publisher with provenance
  - `docs/design/architecture/data-entities.json` — served record and page tables

### AP-33 — External stores are in the inventory

- **Entry uid:** `01a29265-dfc1-789c-8be7-66a5f447836e`
- **Category:** data_principle
- **Statement:** Every persistent store is named with its owner, boundary, retention class and access path; a persistent store that appears in no inventory is drift.
- **Rationale:** A store outside the inventory escapes ownership, retention and access review.
- **Implications:** Every persistent store is named with its owner, boundary, retention class and access path; a store absent from the inventory is drift.
- **Enforcement:** `scripts/check-data-architecture.py --check` external-store inventory; `docs/plans/architecture/data-architecture-review.md` §2. Existing.
- **Derivation:** B2 (GO-07) — Less bespoke tooling
- **Realization:**
  - `scripts/check-data-architecture.py` — external-store inventory check
  - `docs/plans/architecture/data-architecture-review.md` — §2 measured full-scope store inventory

## Approval

The PF-1 v5 catalogue was approved 2026-12-20 by the delegated Architecture Board approver conveyor-approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; the owner decision and adoption date are 2026-12-19 (owner decisions R-01 and R-02). Approved artefact rows are immutable: a change is a new version, never an edit in place, and the v4 row `01a26a20-e88e-71d6-87b4-8aaacace8015` is retained as superseded history. This page is the re-authored successor of the published v4 principles page `01a2757c-9199-7578-9358-31365340f499`; `documents.publish` under an approving decision is the only action that moves its public bit.

## Application

A delivery project applies the principles AP-01…AP-33 in its architecture inception and records the artefacts its phase and plateau require. Citations use `AP-##` and resolve to one catalogue entry. A deviation is a recorded decision, not a silent fork: a compliance review records one level against the cited entries, and a waiver names the accepting owner, the reason, the cost or risk and the reassessment date. The project must fit the blueprint and operate under a live `architecture_contract`; a design gate without that contract is refused.
