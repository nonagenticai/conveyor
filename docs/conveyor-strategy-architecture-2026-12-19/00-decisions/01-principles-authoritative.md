# Conveyor principle catalogue — authoritative decision and catalogue

**Authority:** architecture authority acting on the owner's delegated decision for the recommendation; formal
Architecture Board / owner sign-off of the catalogue text and adoption date remains the owner's (§6).
**Evidence:** re-verified at `origin/main` = `719bff5352` (2026-12-19); line citations were originally measured at `d1e3b86951` and are to be refreshed at issue pickup (NT-1); no live DB queried. Companion inputs (package-relative):
`02-inputs/01-argument-spec-invariants.md`, `02-inputs/02-argument-pf1-architecture-principles.md`,
`01-prior/01-strategy-motivation-report-plan.md` §3/§7/G-04,
`01-prior/02-strategy-motivation-analysis.md` §3.5.

## 1. Decision

**Synthesize one evolved authoritative catalogue: PF-1 v5 — 20 entries in a fresh `AP-01…AP-20` namespace,
carried by the governed `architecture_artifact(type='principles_catalog')` row (the next version superseding
v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`), with SPEC_V2 §3 becoming a checked projection of it.** The
catalogue keeps two groups inside one namespace: **System invariants (AP-01…AP-10)** from SPEC §3 and
**Architecture principles (AP-11…AP-20)** from PF-1, with SPEC P1 and PF-1 P1 merged into AP-11. Neither old
`P#` series survives as an authority: a new `AP-##` makes "P4" stop being two things, and the alias table (§4)
maps every old citation deterministically by source namespace.

- **Why the evolved PF-1 carrier wins.** SPEC §8.1 (`docs/SPEC_V2.md:1519`) defines the architecture-principles
  catalogue as `architecture_artifact(type='principles_catalog')` with entries `{uid, statement, rationale,
  implications}` approved by the Architecture Board. PF-1 is the only artefact of that shape: Board-approved,
  project-scoped, versioned, with `principle_derivation`/`principle_realization` mandatory for Preliminary
  (`crates/actions/tests/architecture_phase_review.rs:17-21`) and CI (`check-p0-notation.py:27,102-116`).
  An authority should be the governed artefact gates and compliance reviews attach to, not a Markdown table.
- **Why SPEC's content wins on coverage.** PF-1 v4 omits nine framework invariants that are real, built controls:
  decision ladder (SPEC P2), card/action/evidence (P3), dual control (P4), measurement before adoption (P5),
  meta-jobs (P6), self-build under gates (P7), fail-closed config (P8), ledgered/budgeted inference (P9), tenant
  configuration over code (P11), and no-speculative-aggregates (P10). Dropping them would demote enforced safety
  and governance to unstated background. v5 folds every one into AP-01…AP-10; nothing is dropped.
- **Why a fresh namespace, not "keep PF-1 P1–P10 and append P11–P20".** Retaining PF-1's P1–P10 would silently
  reinterpret the larger body of existing SPEC-P# citations — every delivery inception (T6/T12/T17/W1/C1), the
  SPEC body/decisions D30/31/34/40/50/77/85, `programme-architecture.md` body and `capability-model.md`
  INV-SVC-1..8 — where P4 = dual control, P2 = decision ladder, P5 = measurement. A fresh `AP-##` makes the
  migration mechanical and auditable, and leaves one unambiguous ID per obligation.
- **Why not SPEC §3 as source with PF-1 as projection.** That keeps two editable texts and two namespaces; under
  our own AP-11 (one record per fact) the catalogue must be one canonical row set. The approved artefact entries
  (plus a committed hash-bound snapshot) are canonical; SPEC §3, the P0 model, derivation and realization are
  checked mirrors, not independently edited definitions.

**Counter-considerations that lost (kept honest).** (a) *SPEC §3 as authoritative (P1–P11 retained)* lost because
SPEC §3 is not the §8.1 governed form (no Board approval, rationale/implications, derivation, realization) and
PF-1's platform content is concrete and schema/test-backed; its coverage/citation argument is honoured by
folding all 11 SPEC invariants into v5 and giving every old P# an explicit mapping. (b) *PF-1 v4 unchanged* lost
because it omits the operating invariants above, its numbering would corrupt SPEC citations, and its evidence
has defects: the realization successor cites `scripts/build-programme-seed.py`, a generator **retired by design**
(`crates/store/src/seed_programme.rs:5-7`, `publish-data.sh:413` — re-point evidence, do not restore); the P0
model/manifest still cite stale row `01a2024a-b65e-7ac0-85ae-9d5faa632ab0`; and benefit derivation has only 7
edges for 10 principles (P2/P3/P6 none). (c) *PF-1 as v4 + P11–P20* lost on citation corruption; (d) *SPEC source + PF-1 projection*
lost on two-text drift. All are resolved by one governed v5 in a fresh namespace.

## 2. The authoritative catalogue (AP-01…AP-20)

**Merge/keep decisions on overlaps.** SPEC P1 + PF-1 P1 are **merged** (AP-11): same "one source of truth"
obligation at enterprise and in-store scope; one entry with both enforcement clauses (ownership matrix + registry
test). **Kept separate:** PF-1 P2 (AP-12, every write through the action envelope — API boundary) vs SPEC P3
(AP-02, work lifecycle card/action/evidence) because only the word "action" overlaps and merging conflates all
writes with work transitions; SPEC P4 (AP-03, independent approval/dual control) vs PF-1 P4 (AP-14, public bit +
renderer safety — PF-1 P4's rationale cites dual control, the statement is publication); SPEC P8 (AP-07,
fail-closed config before first call) vs PF-1 P7 (AP-17, gates that must refuse and be proven to refuse);
SPEC P10 (AP-09, no speculative tables) vs PF-1 P6 (AP-16, computed programme truth); SPEC P1/PF-1 P1 (AP-11)
vs PF-1 P10 (AP-20, estate absorption boundary).

### 2a. Catalogue matrix — ID, group, statement, origin

| ID | Group | Short name | Statement | Origin crosswalk |
|---|---|---|---|---|
| AP-01 | System invariant | Decision ladder | Rule → laya → generation → human: an LLM never selects, routes, classifies or approves. | SPEC P2 |
| AP-02 | System invariant | Card, action and evidence | No work without a card; no transition without an action; no completion without evidence. | SPEC P3 |
| AP-03 | System invariant | Independent approval (dual control) | The executor never approves its own work; dual control applies to every gate, with D77's sole-holder exception recorded on the decision. | SPEC P4 (generalises PF-1 P4 rationale) |
| AP-04 | System invariant | Measurement before adoption | A change to a procedure, prompt, job or code path needs a frozen instrument, a version pin and a noise band before adoption. | SPEC P5 |
| AP-05 | System invariant | Meta-jobs are ordinary jobs | PM, coach, kata, development and operations use the same catalogue, card, run and approval primitives; no role is hard-coded. | SPEC P6 |
| AP-06 | System invariant | Builds itself under its own gates | Development projects change conveyor and dependency repos through the same lane, PR, CI, review, merge and deploy gates. | SPEC P7 |
| AP-07 | System invariant | Fail closed on missing configuration | An unresolved binding, pack, prompt source or tool refuses before the first model call or action, naming what is missing. | SPEC P8 |
| AP-08 | System invariant | Model calls ledgered and budgeted | Every inference call writes an `inference_call` row and is bounded by a per-run and per-tenant budget. | SPEC P9 |
| AP-09 | System invariant | No speculative aggregates | A table or aggregate exists only when a named procedure uses it and a metric reads it; zero-use is retired. | SPEC P10 |
| AP-10 | System invariant | Tenant configuration over code | Every policy, threshold, limit, gate condition and approval kind is a versioned tenant-scoped row with a platform default; code implements mechanisms, never policy values. | SPEC P11 |
| AP-11 | Architecture principle | One record per fact; one model, store, registry | No concept is stored in two systems; the programme is rows in one Postgres database through one action registry, one table and one set of actions per concept. | SPEC P1 + PF-1 P1 (merged) |
| AP-12 | Architecture principle | Every mutation is an action | Every write goes through an action with scope, tenant, precondition and event; no handler, UI or script writes SQL. | PF-1 P2 |
| AP-13 | Architecture principle | Structural tenant isolation | Every tenant-owned table enables and forces row-level security; every query runs under the tenant scope, and a cross-tenant id resolves to 404. | PF-1 P3 |
| AP-14 | Architecture principle | Publication is a decision | A row is public only when an admin's publish decision makes it public; author writes never publish and author markup is never executable. | PF-1 P4 |
| AP-15 | Architecture principle | Versioned, attributable, reversible outputs | Every text output carries author, content hash and revision history; every edit is versioned and restore copies a version forward. | PF-1 P5 |
| AP-16 | Architecture principle | Programme truth is computed | Project status, units, dependencies and expected outputs come from measured sources and are regenerated by scripts, never hand-written. | PF-1 P6 |
| AP-17 | Architecture principle | Gates refuse | A quality gate is a refusal with an actionable reason, exercised by a test that proves the refusal; a gate that never refused in a full cycle is broken. | PF-1 P7 |
| AP-18 | Architecture principle | Typed dependencies, explicit gates | A project dependency is typed and the programme gate enforces its blocking kind; a tranche review is a programme decision on evidence. | PF-1 P8 |
| AP-19 | Architecture principle | Secrets never leave their boundary | A secret is write-only: no action returns its value, and no secret, token or private host enters the public repository or a published output. | PF-1 P9 |
| AP-20 | Architecture principle | One deployable service per concept | A service the organisation depends on is this workspace's own code or an absorbed, contract-tested module behind an action; a second deployment of the same concept is retired. | PF-1 P10 |

### 2b. Rationale, implications, derivation, enforcement/realization

| ID | Rationale (why) | Implications (models / code / gates / org) | Derivation (evidence) | Enforcement / realization (existing path or NEW) |
|---|---|---|---|---|
| AP-01 | Safety and auditability come from deterministic rule and cheapest-correct laya before generation; a model cannot be accountable or bounded as a decider. | Every path declares rule → laya → generation → human; generation results have no route to a state transition; model choice/routing is deterministic config; outputs are drafts behind a gate. | B1 Auditable decisions (GO-01, D30); **NEW edge** in `principle_derivation` | Decision ladder §7; no path from a generation result to a state transition; D30. Existing. Catalogue citation check NEW. |
| AP-02 | Work is accountable only with an owner, a state machine and a proof; handoffs without rows cannot be audited or resumed. | Card is the only work unit; `card_type.definition` declares acceptance; every transition is a typed action; completion refuses without evidence; runs/approvals are rows. | B1 Auditable decisions + B6 Predictable delivery (GO-01/GO-03); **NEW** | Domain layer; `card_type.definition` acceptance; `run`/`approval` rows. Existing. |
| AP-03 | A gate the author can approve cannot refuse; approver independence is what makes a gate evidence of a decision. | Approver ≠ assignee/executor; `decided_by_kind`; dual control on gates; sole active-human tenant may record `self_approval=allowed` on a governance gate via `sole_holder_waiver`; destructive floor untouched. | B1 Auditable decisions (GO-01); **NEW** (PF-1 P4 rationale shares this) | Dual control; `decided_by_kind`; `crates/actions/tests/approval_policies.rs` (`allowed_self_approval_cannot_be_stored`); D77; `architecture_phase_review.rs`. Existing. |
| AP-04 | Trust comes from instruments, not confidence; an unmeasured change is a preference and a moving baseline makes improvement unfalsifiable. | Eval/benchmark version pin, held-out case, noise band and sign-off for each config subject (procedure, prompt, job, role, code); baselines recorded before transitions; adoption is dated. | B1 + GO-06 CMMI-5 (B11), D85/D86; **NEW** (baselines mostly unmeasured, G-06) | Eval/benchmark version pin; sign-offs; noise band; C1/GO-06. Instruments existing; standing measurement instrument gap (parallel track). |
| AP-05 | Meta-jobs are not privileged; special-casing creates hidden paths outside gates and a second workflow engine. | Every role is a `job_key`; meta-work uses the same catalogue/card/run/approval/evidence; new meta-role is a job definition, not a code path. | B5 One model + B2 Less bespoke tooling (GO-02/GO-07); **NEW** | No hard-coded role logic; every role a `job_key`; seed job catalogue; T3–T7. Existing. |
| AP-06 | A privileged self-development bypass makes the process theatre and lets the system alter its own gates undetected. | D34 guardrails; development projects use standard lanes/gates; they cannot weaken their own gates; merge/deploy gates apply. | B3 Self-development (GO-05); **NEW edge** (B3 absent today) | D34 guardrails; merge/deploy gates; T6 closed; conveyor hooks/CI. Existing. |
| AP-07 | Proceeding on missing config produces an unattributable outcome and silently bypasses policy; failing closed turns misconfiguration into an auditable refusal. | `409 *_not_ready` with `blocking[]` before first model call/action; no defaulting or guessing bindings; required config resolved and checked at the boundary. | B1 Auditable decisions (GO-01); **NEW** | `409 *_not_ready` with `blocking[]`. Existing. |
| AP-08 | An unledgered call is unbounded cost and untraceable output; ledger and budget are the floor for cost control and reproducibility. | `inference_call` per call; per-run/per-tenant budgets; refusal on exhaustion (verify `budget_exceeded` at HEAD — T12 doc 2026-11-21 records it absent); cost derived, not stored. | B1 Auditable decisions + B6 Predictable delivery (GO-01/GO-06); **NEW** | `inference_call`; per-run/per-tenant budgets; §7.5. Existing; verify budget refusal at HEAD. |
| AP-09 | Speculative storage is drift and cost without a reader; a table nobody reads becomes an unvalidated shadow truth. | Design review for new tables; D40; usage measured after one programme cycle; `tools.usage` zero-use report; retire or justify zero-use. | B2 Less bespoke tooling + B6 Predictable delivery (GO-07/GO-12); **NEW** | Design review; D40; `crates/actions/src/toolkits/usage.rs` zero-use report. Existing. |
| AP-10 | Policy differs per tenant and changes without a deploy; a hard-coded threshold cannot be evidenced, versioned or gated. | `*_policy`/`*_config` rows with platform defaults; policy change is itself a gate; hard-coded policy value is a review finding; tenant override versioned. | B1 Auditable decisions (GO-01, D50); **NEW** | `*_policy`/`*_config` rows; policy-change gate; `approval_policies.rs`; review finding. Existing. |
| AP-11 | A second store is a second truth that diverges silently; one registry makes permission, audit and replay uniform; pinned references join systems. | Systems join by pinned reference; new capability = table + actions here, not a new service; no private file/cache as truth; ownership matrix §10.1; registry exact set asserted. | B5 One model (existing edge B5→PF-1 P1); secondary B1 | Ownership matrix §10.1; contract test per seam; `crates/actions/src/lib.rs`; `migrations/*.sql`; registry tests. Existing. |
| AP-12 | RFC 9457 errors, `If-Match`/`_version`, revision history and audit hang off the action envelope; direct SQL escapes all of them. | New write = action with schema, scope and test; read-only probe = `BEGIN READ ONLY`; committed action dump matches registry; no direct SQL from handlers/UI/scripts. | B1 Auditable decisions + B5 One model (GO-01/GO-02); **NEW** | `crates/actions/src/invoke.rs`; `committed_action_dump_matches_the_registry`. Existing. |
| AP-13 | A filtered query is one forgotten predicate from a leak; the transaction-local tenant GUC through `begin_scoped` is the only scope path. | RLS ENABLE+FORCE + `tenant_isolation` policy in the table's own migration; foreign-tenant id → 404 not write; session GUC through pooler forbidden; `tenancy_allowlist` for deliberate globals with reason. | B1 + DR-08 multi-tenant boundary (GO-11); **NEW** (data principle DP-2 supports) | `crates/store/src/scope.rs`; RLS in every migration; `a_foreign_tenant_parent_id_resolves_to_404_never_to_a_write`; `scripts/check-data-architecture.py --check`. Existing. |
| AP-14 | Publication is an approval; self-publication bypasses dual control, and executable markup lets content cross into code. | `documents.publish` is the only action moving the public bit; renderer neutralises raw HTML; public surfaces filter on public bit and tenant; preview uses the same renderer. | B1 Auditable decisions (existing edge B1→PF-1 P4) | `crates/actions/src/documents/revisions.rs`; `crates/render/src/markdown.rs`. Existing. |
| AP-15 | An output a reviewer cannot trace to author, version and evidence is not auditable; deletion without history destroys the record. | Work-product aggregates reuse the document model or carry same provenance; deletion is a tombstone; history append-only; restore copies a version forward. | B1 Auditable decisions (existing edge B1→PF-1 P5) | `migrations/0042_document_workflow.sql`; `crates/store/src/document.rs`. Existing. |
| AP-16 | Hand-written status rots first; computed truth with `--check` keeps seed, coverage and published checklist in agreement. | New programme fact gets a generator and `--check`; a document may explain truth but not be its only home; the checklist derives from the standard. | B6 Predictable delivery (GO-12); **NEW** (PF-1 P6 had no edge) | `scripts/build-coverage.py --check`; `crates/store/src/seed_programme.rs`; `scripts/audit-programme-conformance.py`; `scripts/check-output-standard.py`. Existing; `scripts/build-programme-seed.py` retired by design (not restored). |
| AP-17 | A gate that cannot refuse is decoration; publish and dependency gates exist because a publish without evidence happened. | Gate names what is missing and the next step; refusal has a test proving it at the caller boundary; refusal counts tracked per cycle. | B1 Auditable decisions (existing edge B1→PF-1 P7) | `crates/actions/tests/authoring_standard.rs`; `crates/actions/src/programme.rs` (`409 blocked_by`). Existing; refusal-rate instrument NEW. |
| AP-18 | Untyped coupling hides the order the programme needs and lets a blocked dependency be silently ignored. | Inception names dependencies and contract; dependency kind enforced by the gate; deviation is a decision record; tranche review decides on evidence. | B6 Predictable delivery (existing edge B6→PF-1 P8) | `migrations/0044_plan_spine.sql`; `crates/actions/tests/plan_spine.rs`. Existing. |
| AP-19 | The repository and design pack are public, so a leak is permanent; the secret aggregate stores only sealed form. | Credentials referenced, never printed; secret write-only; public output/snapshot scanned before publication; no private host in public docs. | B4 Public collaboration (existing edge B4→PF-1 P9) | `crates/actions/src/documents/secrets.rs`; `scripts/ci/no-private-refs.sh`. Existing. |
| AP-20 | ADR 0005 fixes the absorption sequence; the public repo cannot depend on a private host, and two deployments of one concept drift. | New integration adds an action + client here; retired-service data migrated, not forked; one service = one database = one user; no second deployment of a concept. | B2 Less bespoke tooling (existing edge B2→PF-1 P10) | `docs/decisions/0005-absorption-sequence-and-repo-scope.md`; `crates/actions/src/ops/`. Existing. |

## 3. Where the catalogue lives and how it is governed

- **Canonical source of record:** the approved `architecture_artifact(artifact_kind='principles_catalog')` row
  (PF-1 v5, project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f`, phase `preliminary`, plateau `psa`), its 20
  entries `axis_a: AP-01…AP-20`, `axis_b: short name`, `value: {statement, rationale, implications, evidence,
  category, origin}`; plus the re-authored published page (successor of `01a2757c-9199-7578-9358-31365340f499`).
  A committed hash-bound snapshot (NEW `docs/architecture/principles/catalogue.v5.json`, carrying artefact id,
  version, entry uids and body hashes) is the mirror CI reads. **No hand-maintained second copy.**
- **Projections (checked, not authoritative):** `docs/SPEC_V2.md` §3 is a rendered projection of the 20 entries
  (IDs, short names, enforcement); `docs/architecture/p0/models/preliminary_psa.archimate.json` carries 20
  `principle` elements `ap-01…ap-20`; `principle_derivation.json`/`principle_realization.json` are the binding
  views. A NEW CI check refuses any divergence (snapshot ↔ SPEC §3 ↔ model ↔ derivation ↔ realization).
- **Versioning / re-issue:** approved rows are immutable. Change is only a new version: `architecture.artifacts_create`
  → Board `architecture.artifacts_approve` (approver ≠ requester) → `architecture.artifacts_retire` (or
  `artifacts_supersede`) of v4 with `replaced_by_id`, link derivation to the requirements catalogue, and a
  committed reissue receipt + measurement under `docs/evidence/architecture-links/` asserted by a receipt test
  (the #2340 pattern). Never edit v4 in place; keep the v4 receipt and test as history.
- **Who approves:** the Architecture Board approves the artefact under SPEC §8.1; the owner signs the decision
  record (next D#) and adoption date. Sessions prepare evidence and recommendation only; they never write
  `approved_by`/`owner` rows.
- **Citation syntax:** normative references are `AP-##` (optionally `AP-##@v5`), always resolving to exactly one
  entry uid. Models: element `key` = `ap-01…ap-20`, documentation names `PF-1 v5 AP-##` + entry uid, and the
  element carries `meta.pf1_entry_uid` + `meta.pf1_version='v5'`. Requirements/capabilities/contracts cite
  `AP-##` + entry uid in `capability.meta.principles` (`[{id, entry_uid}]`) and/or element `meta.pf1_entry_uid`,
  with the graph expressed by model edges `principle -[influence]-> goal|outcome` and
  `requirement -[realization]-> principle`. `trace_link` ends at `architecture_artifact` today (`END_TYPES` has
  10 types, no `architecture_artifact_entry`) and has **no `meta` column** (`0002_domain.sql:303-315`);
  **D-8: no `architecture_artifact_entry` trace end and no trace meta column** — do not claim entry-level
  trace_link. `model_element` is added as a trace end in C-U2/CU1 for capability↔element binding. Bare legacy
  `P#` is a lint failure.
- **Conformity checking:** (1) `scripts/ci/check-p0-notation.py` — `PRINCIPLE_KEYS` becomes
  `[f"ap-{i:02d}" for i in range(1, 21)]`; every key drawn in the derivation view and realized in the
  realization view; (2) NEW `scripts/ci/check-principles.py` in `early-gate.sh`/`design-pack.sh` — snapshot ↔
  SPEC §3 ↔ model ↔ views equality; every `AP-##` citation resolves; no bare legacy `P#`; every realization
  evidence path exists at HEAD; every entry has non-empty statement/rationale/implications/derivation.
  **Lint rule (SF-7, exact):** scan set = every tracked text file under `docs/**` (`.md`, `.json` model/
  artefact/manifest files, `.mmd`, `.js`), `.claude/skills/**`, `crates/**` (`.rs` comments/strings),
  `scripts/**`, `seed/**`, plus `docs/SPEC_V2.md`; binary assets (`.png`, `.woff2`, `.tgz`) and gitignored
  build outputs are skipped by extension/`.gitignore`. A `P<n>` token is a **citation** when it matches
  `(?:SPEC|§|PF-1|data|principle|Principle)[^.\n]{0,24}\bP-?\d{1,2}\b` or `\bP-\d{2}\b` (design-fixture form);
  every matching citation must be an `AP-##` or appear in the §4a crosswalk alias table — otherwise the check
  exits non-zero naming `file:line` and the matched text. **Allowlist (non-principle `P#`):** `seed/output-standard.json`
  (`"severity": "P1"…` priority labels), `seed/catalogue.json` (`"label": "P0"…"P3"` labels),
  immutable approved artefact bodies and historical evidence/receipts (`docs/evidence/**`), historical
  design-pack snapshots (`docs/design/data/issues.json`, `docs/architecture/content/**`,
  `docs/architecture/gemba-walk/**`), and the §4a alias table itself; these paths are excluded by name and
  the allowlist is asserted to shrink as old artefacts are superseded (no new allowlist entry without an
  owner note). `docs/design/v2.js` P-01…P-06 is migrated by P-U2, not allowlisted. Ambiguous bare `P<n>`
  not resolvable by source namespace is refused with `file:line` (never silently passed). (3)
  `architecture.phases_advance`/`artifacts_create`/`artifacts_approve` refuse a `principles_catalog` whose keys,
  count or snapshot hash mismatch (Preliminary mandatory set already refused by `architecture_phase_review.rs`);
  (4) Phase-G `architecture_compliance_review` records one level per project against AP entries; deviation only
  by `architecture_waiver` naming owner, reason, cost/risk and review date; (5) `principles.list` returned no
  rows (claims.json:781, 2026-12-18), so `governed_asset(kind='principle')` holds no duplicate — assert a guard/test
  that refuses a duplicate of a PF-1 entry (or generated mirror bound by `meta.pf1_entry_uid` + hash).
- **Motivation layer / capability connection:** principle elements in `models.*`/P0 with pinned edges
  `driver|assessment -[influence]-> goal`, `outcome -[realization]-> goal`, `principle -[influence]-> goal|outcome`,
  `requirement -[realization]-> principle`; derivation entries link benefits B1–B6 (all 20 in v5, not 7/10);
  realization entries link core elements (`application_component|system_software|artifact|business_service`)
  `-[realization]-> principle`. The forthcoming capability catalogue cites `AP-##` per capability in
  `capability.meta.principles` (`[{id, entry_uid}]`) plus element `meta.pf1_entry_uid`, and binds one capability
  row to its model element by `trace_link` (`traces`); per D-8 there is no entry end and no link meta column.
  Data principles become **DP-1…DP-13** (subordinate domain extension, crosswalked to AP-11/13/15/16/17, no bare
  `P#`).

## 4. Migration / change list and crosswalk

### 4a. Old → new crosswalk (alias table)

| Legacy source | Old ID | New ID | Note |
|---|---|---|---|
| SPEC_V2 §3 | P1→AP-11 · P2→AP-01 · P3→AP-02 · P4→AP-03 · P5→AP-04 · P6→AP-05 · P7→AP-06 · P8→AP-07 · P9→AP-08 · P10→AP-09 · P11→AP-10 | | SPEC P1 merged into AP-11 with PF-1 P1 |
| PF-1 v4 | P1→AP-11 (merged) · P2→AP-12 · P3→AP-13 · P4→AP-14 · P5→AP-15 · P6→AP-16 · P7→AP-17 · P8→AP-18 · P9→AP-19 · P10→AP-20 | | PF-1 P1/P4 rationale re-homed to AP-11/AP-03 |
| Data architecture (Phase C + review §3.1) | DP-1…DP-6, DP-7…DP-13 | retain `DP-1…DP-13` | subordinate domain extension; cite parent AP; retire bare P# |
| Design fixture `docs/design/v2.js` | P-01…P-06 | replace with AP fixture or neutral ids | non-normative study fixture; P-01→AP-11, P-02→AP-17/02, P-03→AP-10, P-04→retire (reuse→AP-20), P-05→AP-03, P-06→AP-04 |

### 4b. Committed repo changes (exact files, nature)

- `docs/SPEC_V2.md` — §3 L250-264: replace P1–P11 table with checked projection of AP-01…AP-20 + alias note;
  re-key in-body `P#` at L109, 527, 702, 728, 814, 1049, 1104, 1111, 1721, 2244, 2288, 2521, 2591 (plus L1063,
  2625, 2637, 2642, 2706, 2745, 2885) and decisions §15 L2648–2748 (D30 L2668, D31 L2669, D34 L2672, D40 L2678,
  D50 L2688, D77 L2716, D79 L2718, D85 L2725) to AP-##; add decision row (next D#) recording the synthesis.
- `docs/plans/architecture/programme-architecture.md` — §2 L36-54: delete false "PF-1 = SPEC P1–P11 adopted
  unchanged"; state single PF-1 v5 catalogue AP-01…AP-20; re-key body L126,133,141,143,153,219,239,282
  (P3→AP-02, P2→AP-01, P5→AP-04, P6→AP-05, P1→AP-11, P10→AP-09) and L177 data-principle pointer to DP-*.
- `docs/architecture/p0/models/preliminary_psa.archimate.json` — re-key `p1…p10` → `ap-11…ap-20`; add
  `ap-01…ap-10` elements; add influence edges (all 20 → goal/outcome) and realization edges (all 20); fix title/
  description/row id `01a2024a-…` → v5; update view objects. `docs/architecture/p0/manifest.json` — fix source
  row id; list 20 keys. `docs/architecture/p0/artefacts/principle_derivation.json` + `principle_realization.json`
  — purpose/scope to 20 entries, B1–B6, v5 id; `solution_concept` unchanged.
- `scripts/ci/check-p0-notation.py` — L27 `PRINCIPLE_KEYS` → `ap-01…ap-20`; assert all 20 derived+realized;
  `scripts/ci/tests/check-p0-notation.sh` — update verify scenario fixture if keys named.
- **NEW** `scripts/ci/check-principles.py` + wiring in `scripts/ci/early-gate.sh` and `scripts/ci/design-pack.sh`
  — snapshot↔SPEC↔model↔views equality, citation resolution, legacy-P# ban (scan set `docs/**`, `docs/SPEC_V2.md`,
  `.claude/skills/**`, `crates/**`, `scripts/**`, `seed/**`; allowlist `seed/output-standard.json` severity
  labels, `seed/catalogue.json` labels, immutable approved artefact bodies/historical evidence; refuses
  ambiguous `P<n>` with `file:line`; see §3), evidence-path existence.
- **NEW** `docs/architecture/principles/catalogue.v5.json` — canonical committed snapshot (artefact id/version,
  entry uids, body hashes, crosswalk).
- `docs/evidence/architecture-links/` — NEW `principles-v5-reissue.md` + `.measure.json` (20 entries AP-01…AP-20,
  v5 supersedes `01a26a20-…`, document page, verifier verdict, snapshot hash); `scripts/ci/tests/architecture_reissue_evidence.sh`
  — keep v4 assertions and add v5 receipt assertions (do not rewrite v4 history).
- `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-…md` (derivation) and `…01a2024b-6fec-…md`
  (realization) — re-author in place/successor: add missing benefit edges (AP-01,02,03,04,05,06,07,08,09,10,12,13,16)
  and one realization row per AP; re-point the retired `scripts/build-programme-seed.py` evidence to
  `crates/store/src/seed_programme.rs`, `scripts/build-coverage.py --check` and
  `scripts/audit-programme-conformance.py` (retired by design — do not repair or restore); update row references
  to v5.
- `docs/plans/T9-architecture-capability.md` L48 (PF-1 status pointer) and
  `docs/plans/P0-programme-definition.md` §3 item 14 L91-96 (20-entry catalogue wording).
- `docs/plans/inception/{T6,T12,T17,W1,C1}/02-architecture-design.md` — re-key P# per crosswalk (T6 L30,33,36,47,59,77,81;
  T17 L57,68,74,75,84; W1 L131-133,140,145-146; C1 L112-119; T12 L24,42,54).
- `docs/plans/architecture/capability-model.md` L311-321 — INV-SVC-1..8 source refs → AP IDs.
- `docs/design/architecture/data-architecture.md` §2 L42-64 → DP-1…DP-6 with AP parents;
  `docs/plans/architecture/data-architecture-review.md` §3.1 L146-154 → DP-7…DP-13.
- `docs/design/v2.js` L5984-5990 — replace divergent P-01…P-06 fixture with AP-based/neutral fixture.
- `crates/actions/src/toolkits/usage.rs:2` comment P10→AP-09; `docs/decisions/0006-tool-absorption-grouping.md:35`
  P10→AP-09/AP-20; `crates/actions/tests/approval_policies.rs:6` (P4 is at `:6`, under the §5.4 rule; lines 10-11 are `mod support`/use) P4→AP-03;
  `docs/evidence/t9-live/README.md` ART.14 pointer; `docs/evidence/record-w3/facts/requirements-catalog.facts.json`
  L1147-1255 (regenerate, do not hand-edit if a generated facts file).
- `crates/actions/tests/architecture_phase_review.rs` — fixture "PF-1" reference → v5; add a test that
  `phases_advance` refuses a mismatched catalogue snapshot/keys.
- `scripts/check-data-architecture.py` / data check — assert DP refs resolve to AP parents; no bare P#.
- **Do not touch** `seed/output-standard.json` / `seed/catalogue.json` occurrences of "P1" (severity/label, not
  principle citations) — the namespace lint must be context-scoped, not a blind text replace.

### 4c. Live DB / governance changes (not committed; sanctioned actions only)

1. `architecture.artifacts_create` — v5 principles_catalog, project PLATFORM, 20 entries axis_a AP-01…AP-20
   (statement/rationale/implications/evidence/category/origin), document re-authored through the documents
   workflow (the principles page successor; `documents.publish` only mover of the public bit).
2. `architecture.artifacts_approve` — Board approval through the gate (approver ≠ requester; if `403 human_only_gate`,
   use the `conveyor-gate-approval` sanctioned path); record decision row.
3. `architecture.artifacts_retire` (or `artifacts_supersede`) — v4 `01a26a20-…` with `replaced_by_id` v5;
   `architecture_artifact_link` derivation: requirement catalogue `01a227ab-…` re-pointed to v5.
4. Re-author the principles output page (new document version/successor; do not edit the approved body) and
   publish; record new document id in the receipt; re-run `verify-claims` for the page/actions; keep a fresh
   verifier's receipt for the re-issue (as #2340).
5. Optional/only if required by Board: `architecture.board_decide` recording the principle-set adoption.

## 5. Candidate delivery units (BDD-ready skeletons; one issue = one branch = one PR)

**Dependency order:** P-U1 → P-U2 → P-U3. ID `AP-##` in this file is the contract; P-U1 lands the catalogue and
snapshot, P-U2 migrates citations/models/checks, P-U3 refreshes derivation/realization and hardens gates.
**Unit prefixes:** `P-U#` = this principle decision; `C-U#` = capability catalogue decision (prior `CU#` aliases
are crosswalked in `00-decisions/02-capability-catalogue-decision.md` §6 — not identity aliases); `DU#` = data
architecture evolution. Emit each as a full issue
body via `issue-create` (INVEST DoR, `@verify` per scenario, per-scenario DoD); IDs below are proposed, unique.

**P-U1 — Publish the evolved principle catalogue v5 and its checked SPEC projection**
*As the owner/Architecture Board, I want one approved architecture-principles catalogue (PF-1 v5, AP-01…AP-20) with
statement/rationale/implications/derivation for every entry and SPEC §3 as a checked projection, so models,
requirements, capabilities and contracts cite one unambiguous vocabulary.*
- `@verify=principles-v5-1` Given the committed `catalogue.v5.json` snapshot, when the projection check runs, then
  every AP-01…AP-20 id/name/statement/enforcement matches SPEC §3 and the snapshot names artefact id, version and 20 entry uids.
- `@verify=principles-v5-2` Given the v5 re-issue receipt, when the receipt test runs, then v5 is approved and
  project-scoped with entries AP-01…AP-20 superseding `01a26a20-…`, while the v4 receipt assertions still pass.
- `@verify=principles-v5-3` Given any entry, when read from the snapshot, then it has non-empty statement,
  rationale, implications, category, origin, derivation link and realization evidence path existing at HEAD.
- `@verify=principles-v5-4` Given the catalogue decision, when decision §15 is read, then one recorded decision
  names AP-01…AP-20, the v5 artefact and the old→new crosswalk.

**P-U2 — Namespace and ID migration with citation lint**
*As a solution architect, I want every model, requirement, capability, contract and document re-keyed from the two
old P-series to AP-## with a CI lint that refuses ambiguous citations, so "P4" means one thing everywhere.*
- `@verify=principles-ns-1` Given all tracked docs/models/comments in the declared scan set (`docs/**` incl.
  `docs/SPEC_V2.md`, `.claude/skills/**`, `crates/**`, `scripts/**`, `seed/**`), when `check-principles.py` runs,
  then no bare legacy `P#`/`P-0#` principle citation remains outside the crosswalk alias table and the named
  non-principle allowlist (`seed/output-standard.json` severity labels, `seed/catalogue.json` labels,
  immutable approved artefact bodies/historical evidence); every `AP-##` resolves to one entry; and an ambiguous
  `P<n>` citation is refused with a `file:line` message.
- `@verify=principles-ns-2` Given `preliminary_psa.archimate.json`, when `check-p0-notation.py` runs, then
  `PRINCIPLE_KEYS` is `ap-01…ap-20` and all 20 are drawn in the derivation view and realized in the realization view (exit 0).
- `@verify=principles-ns-3` Given an old ID cited with its source namespace (`SPEC P#` or `PF-1 P#`), when the
  crosswalk is consulted, then it maps to exactly one AP-## (SPEC P1 and PF-1 P1 both → AP-11).
- `@verify=principles-ns-4` Given the P0 manifest and model documentation, when checked, then no stale row id
  `01a2024a-…` remains and the v5 reference is current.

**P-U3 — Derivation/realization refresh and CI/phase-gate enforcement**
*As a programme architect, I want every AP entry derived from a benefit/goal and realized by an existing code path
at HEAD, and Preliminary to refuse a conflicting catalogue, so the catalogue is compliance-checkable evidence.*
- `@verify=principles-der-1` Given the 20 AP entries, when derivation/realization checks run, then every entry has
  ≥1 benefit/goal derivation edge (B1–B6) and ≥1 realization path that exists at HEAD; retired
  `scripts/build-programme-seed.py` references are re-pointed to `crates/store/src/seed_programme.rs`,
  `scripts/build-coverage.py --check` and `scripts/audit-programme-conformance.py` (never restored).
- `@verify=principles-der-2` Given a Preliminary phase advance with a principles_catalog whose keys/count/hash
  mismatch the snapshot (or missing derivation/realization), when `architecture.phases_advance` runs, then it
  refuses naming the defect.
- `@verify=principles-der-3` Given an architecture compliance review/contract citing AP-##, when reviewed, then
  each cited ID resolves and one compliance level (or waiver with owner + review date) is recorded.
- `@verify=principles-der-4` Given the re-authored principles page and successors, when the live receipt is read,
  then the page document id/hash and the successor links name v5 and the reissue measurement is recorded.

## 6. Risks/guardrails and what remains the owner's call

- **Namespace collisions / blind replace:** bare `P#` appears as a non-principle label in seed output-standard and
  catalogue fixtures; the lint scans the declared set (`docs/**`, `docs/SPEC_V2.md`, `.claude/skills/**`,
  `crates/**`, `scripts/**`, `seed/**`) with the named allowlist (`seed/output-standard.json` severity labels,
  `seed/catalogue.json` labels, immutable approved artefact bodies/historical evidence, the crosswalk table),
  refuses ambiguous `P<n>` with `file:line`, and migrates by source namespace, never a global find/replace.
  Also retire `P-01…P-06` fixture and namespace data principles as DP-*.
- **Breaking citations in decisions/contracts:** SPEC body, D30/31/34/40/50/77/85, five inceptions, HLD model,
  INV-SVC, requirements facts, comments. Mechanical alias + review; **approved artefact bodies and contracts are
  immutable** — re-key only in new versions/annotations, never edit approved history; record "re-keyed from old P#".
- **Governance theatre:** an approved row with no consequence. Guardrail: snapshot↔SPEC↔model↔views↔evidence-path
  CI check, phase-advance refusal, every entry carrying derivation and realization.
- **Standards cosplay:** claim only the profile-scoped governed `principles_catalog` per §8.1; no full TOGAF/ArchiMate
  certification claim (§8.6 wording stands).
- **Re-issue integrity of the approved artefact:** v4 is immutable; v5 is a new version + fresh verifier + receipt/
  measure + supersession via sanctioned action; re-author the page through `documents.publish`; keep v4 evidence and test.
- **Retroactive traceability:** old designs were authored against SPEC/PF-1 meanings; do not claim they were authored
  against AP; the crosswalk is the record. Facts snapshots regenerate from source, not hand-edited.
- **PF-1 evidence defects to re-point, not hide:** stale row id `01a2024a-…`; 7/10 derivation edges; derivation
  scope B1 vs B1–B6; realization evidence citing retired `scripts/build-programme-seed.py` (retired by design —
  re-point to `seed_programme.rs`, `build-coverage.py --check`, `audit-programme-conformance.py`; do not
  restore). Per D-8 there is no `architecture_artifact_entry` end or trace meta column (do not claim one); the
  `model_element` trace end is added in C-U2/CU1.
- **Owner/Board formal sign-off still required (substance already decided under delegated authority):** formal
  Board/owner sign-off of the AP-01…AP-20 text/IDs, the decision row and **adoption date**; whether DP-1…DP-13
  are folded into v5 now or kept as a crosswalked domain extension; and any waiver for live compliance reviews
  that still cite old P#s. Cross-doc principle-compliance owner decisions (same rows as C O-9…O-12 / D D-9…D-12):
  (a) **AP-03 + AP-12 seed bootstrap** — the seed import is a **direct store write** (not through the action
  envelope) that writes the tenant-owned business catalogue, so it needs both the AP-03 publish-gate bootstrap
  and the AP-12 action-envelope bootstrap recorded together in owner decision C O-9/D-9. The importer is
  changed: `CapabilityImport` gains `domain`/`owner_role` (portfolio defaults from the seed row),
  `import_capability_tx` becomes **create-only per `(tenant_id, code)` (`ON CONFLICT DO NOTHING`)** instead of
  its current update-on-diff upsert (`crates/store/src/capability.rs:740-808`, which hard-codes default portfolio
  and domain `"operations"`), and domain/portfolio come from the seed row. The active seed is the **21
  capabilities C-01…C-10, C-12…C-22** (C-11 DEFERRED, excluded; the catalogue defines 22). Recommended: seed as
  `draft` and publish through `capabilities.publish` (human gate `capabilities.rs:382-426`), with a recorded
  owner bootstrap exception for both AP-03 and AP-12 only where no second approver exists and tied to the
  `seed/capability-catalogue.json` hash;
  (b) **AP-11 disclosed dual representations** — capability row↔element and SAFe `value_stream` row↔element
  bound one-to-one by `trace_link`, and `capability.meta.principles` redundancy vs influence edges; recommended:
  ratify O-5 with the row authoritative and `meta.principles` the canonical capability citation, influence edges
  the canonical graph expression; (c) **AP-09 C-11 zero-use** — C-11 is DEFERRED and **not seeded active**
  (active seed = 21 capabilities, C-01…C-10, C-12…C-22); the ID/definition stay in the catalogue table as
  DEFERRED and are excluded from active rows/planning reads until M3 opens (owner decision O-11; owner may
  override); (d) **AP-04 instruments** — new deterministic procedures `benefits.trace`, `capabilities.portfolio` and
  the seed import; recommended: frozen fixture set + version pin as the instrument, statistical noise band N/A
  for deterministic reads/seeds (or defer adoption until an instrument exists).

## 7. Verification log (line citations originally measured at `origin/main` `d1e3b86951`; re-verified at `719bff5352` 2026-12-19 where noted, read-only)

1. `docs/SPEC_V2.md:250-264` carries §3 "Principles — hard invariants" P1–P11 (verbs/mechanisms); `:1519` §8.1
   requires `architecture_artifact(type='principles_catalog')` entries `{uid, statement, rationale, implications}`
   approved by the Architecture Board.
2. `docs/plans/architecture/programme-architecture.md:4` is `status: draft`; `:38-54` claims PF-1 = SPEC P1–P11
   "adopted here unchanged" while the table and body (`:126,133,141,143,153,219,239,282`) use SPEC meanings — the drift.
3. `docs/architecture/p0/models/preliminary_psa.archimate.json:37-94` has `p1…p10` with PF-1 titles (P1 one model,
   P4 publication is a decision, …), relationships `d4–d13` influence (`:147-206`) and `r1–r10` realization (`:207-266`); description and
   `docs/architecture/p0/manifest.json` cite stale row `01a2024a-b65e-7ac0-85ae-9d5faa632ab0`.
4. `scripts/ci/check-p0-notation.py:27` `PRINCIPLE_KEYS = [f"p{i}" for i in range(1, 11)]`; `:102-116` require
   every key drawn in derivation and realized in realization; wired via `scripts/ci/tests/check-p0-notation.sh` at
   `scripts/ci/design-pack.sh:84`.
5. `docs/evidence/architecture-links/2026-12-12-reissue.md`/`.measure.json`: v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`
   approved, project-scoped PLATFORM, 10 entries P1–P10, supersedes v3 `01a2618d-…`; page `01a2757c-9199-7578-9358-31365340f499`
   PROVEN (`claims.json:1580` at `origin/main`; `:1576` at `d1e3b86951`); `scripts/ci/tests/architecture_reissue_evidence.sh` asserts the receipt.
6. `docs/evidence/t9-live/pf1-20261210T200252Z.json:337-474` has per-entry statement/rationale/implications/evidence;
   `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-…md` has only 7 benefit edges
   (B5→P1; B1→P4/P5/P7; B4→P9; B6→P8; B2→P10; P2/P3/P6 none); realization successor lists `scripts/build-programme-seed.py`,
   which is **retired by design** (`crates/store/src/seed_programme.rs:5-7`, `publish-data.sh:413`) — re-point the evidence, do not restore; `crates/actions/tests/architecture_phase_review.rs:17-21` makes
   `principles_catalog` + derivation + realization mandatory for Preliminary; `crates/actions/src/architecture.rs`
   has `artifacts_create/approve/supersede/retire/link`, `phases_advance`, `board_decide`.
7. `crates/actions/tests/approval_policies.rs:6` cites P4 under the §5.4 rule (confirmed at `719bff5352`: line 6 is `` `self_approval` is the requester's exclusion under §5.4/P4``; lines 10-11 are `mod support;`/`use`); it tests `allowed_self_approval_cannot_be_stored`;
   `crates/actions/src/toolkits/usage.rs:2` cites SPEC §3 P10; `crates/store/src/trace_link.rs` `END_TYPES` has 10
   types (no `model_element`/`architecture_artifact_entry`); `docs/design/v2.js:5984-5990` has divergent P-01…P-06;
   `docs/design/architecture/data-architecture.md:42-64` has separate data principles P1–P6 (review `:146-154` P7–P13);
   no principle rows in `seed/`; `principles.list` returned no rows (`claims.json:781`, 2026-12-18).
8. `docs/plans/inception/{T6,T17,W1,C1,T12}` and `docs/plans/architecture/capability-model.md:311-321` cite SPEC-P#
   meanings; `docs/plans/T9-architecture-capability.md:47-50` (phrase at `:50`) records PF-1 "proposed for P0 acceptance";
   `docs/plans/P0-programme-definition.md:91-96` §3 item 14 requires the principles catalogue with statement/rationale/implications.

---

## Enhancement addendum (2026-12-19, post-review)

**Status: NEW — added after the sign-off review; not part of the decided text above.** Method notes grounded in the TOGAF ADM source decks (`03-sources/01-deck-togaf-adm-non-agentic.md`, `03-sources/02-deck-adm-applied-architecture-capability.md`). Every new item is labelled **PROPOSED** or **GAP** and is not decided; the decisions are AP-01…AP-20 and §1–§6 only.

### A. AP-01…AP-20 → TOGAF Preliminary / Phase G compliance and waiver cycle

- **Source grounding.** The Preliminary Phase list includes Architecture Board, Architecture compliance, Architecture contracts, Architecture governance, Architecture maturity analysis and development planning, and Architecture Skills Framework (`03-sources/01` slide 2; same list in `03-sources/02` slide 2). The governance framework supports architecture compliance and is the foundation of Implementation Governance in ADM Phase G (`03-sources/01` slide 18; Phase G = Implementation Governance, slide 7). The deck's compliance review uses **six categories** — Irrelevant, Consistent, Compliant, Conformant, Fully conformant, Non-conformant (`03-sources/01` slide 13) — and says to define "a formal review process, waiver approval and ongoing waiver management" (slide 13). The waiver cycle is a Plan–Do–Check–Act governance process: deviation decisions reject the change, mitigate the deviation, or accept it for a defined period through a waiver; waivers have an approval and reassessment process; asset owners accept the risks of deviations; a review calendar is maintained (example: six risk reviews a year) (`03-sources/01` slide 51; same in `03-sources/02` slide 51). The deck does not include detailed principle definitions (`03-sources/01` slide 39); AP-01…AP-20 come from SPEC §3 + PF-1 as decided in §1–§2.
- **What the decision already fixes.** Phase-G `architecture_compliance_review` records one level per project against AP entries, and a deviation goes only through `architecture_waiver` naming owner, reason, cost/risk and review date (§3 bullet 4); AP-01…AP-20 are the principles catalogue; Preliminary refuses a missing/conflicting catalogue (`architecture_phase_review.rs:17-21`).
- **GAP:** the compliance-review "one level" has no fixed vocabulary mapped to the six TOGAF categories (slide 13); no approval/reassessment cycle, review calendar or asset-owner risk-acceptance record is specified for `architecture_waiver` (slide 51).
- **PROPOSED (not decided):** adopt the six categories (slide 13) as the enumerated `architecture_compliance_review` level vocabulary against AP-01…AP-20; map `architecture_waiver` to the slide-51 lifecycle (reject / mitigate / time-boxed waiver with approval, asset-owner acceptance and scheduled reassessment); add a Preliminary governance dossier covering the compliance procedure, waiver management and the architecture contract chain (`03-sources/01` slides 2, 15–16).
- **PROPOSED (not decided):** define a small KPI set for governance — indicator, measurement frequency, method and target — covering principle compliance and waiver controls (`03-sources/01` slide 49).

### B. PF-1 v5 derivation/realization obligation (method note)

- **Decided obligation (not new):** every AP-01…AP-20 entry must carry at least one derivation edge (`principle -[influence]-> goal|outcome`; benefits B1–B6) and at least one realization path (`application_component|system_software|artifact|business_service -[realization]-> principle`) existing at HEAD (§2b; §3 "Motivation layer / capability connection"; P-U3 `@verify=principles-der-1`). For the two P0 views the rules admit only driver/assessment/principle `-[influence]-> goal|outcome` and outcome `-[realization]-> goal` in the derivation view, and core `-[realization]-> principle` in the realization view (`check-p0-notation.py:89-116`); Preliminary requires `principles_catalog` + `principle_derivation` + `principle_realization` (`architecture_phase_review.rs:17-21`).
- **GAP (as at 2026-12-19):** the committed P0 model still carries `p1…p10` with 7 derivation edges for 10 principles (`preliminary_psa.archimate.json:37-94,147-266`; §7 items 3 and 6), so the 20-entry v5 model, its 20-element views, `PRINCIPLE_KEYS = ap-01…ap-20` and the 20-entry receipts are not yet authored. Do not claim the obligation is met until `check-p0-notation.py` and `check-principles.py` pass on all 20 entries (P-U1/P-U2/P-U3).
- **PROPOSED (not decided):** extend the offline checker (extend `model-artefacts.py --check` / `check-p0-notation.py`; no Rust compile) to assert for every AP-01…AP-20: an entry exists, ≥1 derivation edge, ≥1 realization edge, and every realization evidence path exists at HEAD — reporting "profile/ID/reference legality verified offline; rendering, hashing, DB and phase-gate behaviour not verified".
