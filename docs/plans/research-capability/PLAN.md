---
document: research-capability-plan
version: 1
status: draft
owner: research-capability lane
baseline: origin/main@e14904175c
measured: 2026-12-22
---

# Research capability — delivery plan

**Lane:** `lane/research-capability` · **Worktree:** `.worktrees/research-capability` ·
**Tracking issue:** #3423 · **Design:** `README.md`

Each slice is a commit group on the lane. A **major work item** (one or more slices that ship a
coherent capability) is one PR: push the lane HEAD to `issue/<lead-n>-<slug>` and open one
non-draft PR with `Closes` lines. Slices never get their own PR. Order is dependency order; a slice
may be re-scoped at pickup from the measured code, never silently.

Common gates before every commit/push (never a local Rust compile — `preflight.yml` is the compile
loop on the pushed lane branch):

```bash
bash scripts/ci/early-gate.sh
bash scripts/ci/push-check.sh
bash scripts/ci/gate-affected.sh          # before a PR; GATE_AFFECTED_REMOTE=m1 for the remote gate host
```

Every new migration also moves: `crates/store/src/migrate.rs` (embedded MIGRATOR vector),
`scripts/check-migration-ledger.py`, `scripts/grants-runtime.sql` (the migrator re-applies it; no
GRANT inside a migration), and every new action needs a sample in
`crates/actions/tests/parity_http_mcp.rs` (`samples(&ctx)`).

---

## R1 — Research organisation and profile

**Status (2026-12-22): implemented on `lane/research-capability`, committed locally; static gates
green; compile-time validation deferred (see `NEXT-SESSION.md`).** Re-scope taken at pickup:
`research_profile_pin` (a small table + `research.profile_pin` action) was added so the R1.2
pinned-project acceptance has a typed pin; the `research.*` scope is deferred (actions reuse
`governance:read`/`governance:write`); RACI `A` and the governance-body/meeting-type seed are
deferred to the research-governance slice. AHTAPol's five new jobs were placed in its existing
departments (assessment: `research_lead`, `legal_analyst`; evidence: `data_extractor`, `appraiser`;
guidelines: `legal_governance_owner`).

**Objective.** The research capability exists as conveyor organisation rows and a versioned
solution profile, not as code branches.

- `seed/organisation.json`: add industry `research` (tenant `research`) with departments
  `research_governance`, `discovery`, `evidence`, `synthesis`, `legal`, `output` and the jobs in
  README §4.2; complete AHTAPol's draft jobs and add its missing research jobs
  (`research_lead`, `data_extractor`, `appraiser`, `legal_analyst`, `legal_governance_owner`).
- Migration `0NNN_research_profile.sql`: `research_profile`, `research_profile_version`
  (versioned; active version per tenant/profile key; schemas and policy in jsonb; forced RLS).
- Actions `research.profile_create`, `research.profile_version`, `research.profile_activate`,
  `research.profile_get`; `research_profile` stores field vocabulary, schemas, allowed transitions
  and gates, role mappings, templates, enabled methods, terminology bindings, interpretation
  ceiling, retention/rights policy.
- Project type `research` in the project-type catalogue: phases `protocol → corpus → screening →
  extraction → appraisal → synthesis → analysis → publication → close`, gates protocol-lock,
  screening-complete, extraction-accepted, appraisal-judged, publication.
- Position `legal_governance_owner` seeded **vacant** with `position_authority` over
  `research.interpretation_accept` and the regulatory ADR acceptance; RACI `A` over the research
  governance body's subjects.

**Acceptance.**
- `@verify=R1.1` seeding a fresh tenant installs the research industry, departments and jobs
  idempotently; a second run creates nothing.
- `@verify=R1.2` a profile version is immutable once activated; activating a new version leaves a
  project pinned to the old one reproducible.
- `@verify=R1.3` the `research` project type materialises the nine phases and the five gates.
- `@verify=R1.4` the legal-governance seat is vacant and resolves `research.interpretation_accept`
  to `409 position_vacant`.

## R2 — Protocol and corpus

**Status (2026-12-22): implemented on `lane/research-capability`, committed locally; static gates
green; compile-time validation deferred (see `NEXT-SESSION.md`).** Re-scope taken at pickup
(owner decisions, 2026-12-22):

- `research_source` (with `research.source_register|get`) is pulled forward from R3 so a corpus
  member can reference all three targets (`research_source` / `document` / `source`) as planned.
- `research_corpus_version` was added beside `research_corpus` and `research_corpus_member`: a
  corpus is versioned (`open` → `sealed`), a sealed version refuses member changes (store
  refusal + the 0248 trigger) and returns its pinned member hash list, and adding to a sealed
  corpus opens the next version from the sealed member set.
- The dedicated scopes `research:read` (open read) and `research:write` (member) were introduced
  now; R1's five actions moved off `governance:*`. `Scope::ALL` is 87 today (86 when R2 added the
  pair; `crates/actions/src/spec.rs` asserts the current count).
- `research.protocol_lock` is a two-step approval gate: it opens `research.protocol.lock` on the
  target `research_protocol_version/<id>` (human-only, like the strategy gates) and
  `apply_research_gate_effect_tx` inside `approvals.decide` freezes the version, superseding the
  protocol's prior locked version.
- The R1 data-architecture catalogue drift (`check-data-architecture.py --check` was red: the
  three R1 tables uncatalogued, the `project` unique target uncatalogued) is fixed in the same
  slice, together with the R2 tables and the `document`/`source` unique targets.

**Objective.** A research protocol is versioned and lockable; a corpus is a versioned, sealed set
of sources.

- Migration: `research_source`, `research_protocol`, `research_protocol_version`,
  `research_corpus`, `research_corpus_version`, `research_corpus_member`; forced RLS; immutable
  versions; `(tenant_id, id)` unique targets on `document` and `source`; the sealed-corpus
  immutability triggers.
- Actions: `research.source_register|get`, `research.protocol_create|version|lock|get|list`,
  `research.corpus_create|add|seal|get`.
- Protocol version carries question (PICOTS-like fields), eligibility criteria, outcomes,
  methods and automation policy; `lock` is a gate (approval) and freezes the version.
- Corpus members reference `source`/`document`/`research_source`; `seal` pins member content hashes.

**Acceptance.**
- `@verify=R2.1` a locked protocol version refuses amendment; an amendment is a new version.
- `@verify=R2.2` a sealed corpus version refuses member changes and returns its member hash list.
- `@verify=R2.3` cross-tenant reads of protocol/corpus rows return zero and unscoped writes are
  refused by RLS.

## R3 — Evidence spine

**Status (2026-12-22): implemented on `lane/research-capability`, committed locally; static gates
green; compile-time validation deferred (see `NEXT-SESSION.md`).** Re-scope taken at pickup (owner
decisions, 2026-12-22):

- Acceptance is always a human-only approval gate: `research.observation.accept` and
  `research.claim.accept` open a gate on `research_observation/<id>` / `research_claim/<id>`, and
  `apply_research_gate_effect_tx` inside `approvals.decide` applies the transition. Both gates
  (and the two supersede gates) are in the approval store's human-only list.
- Supersession is a separate gate action — `research.observation_supersede` /
  `research.claim_supersede` open `research.observation.supersede` / `research.claim.supersede`
  on the accepted row with `meta.successor_id` naming the accepted correction; the effect flips
  the old row to `superseded`. The prior row stays accepted until the gate is approved. Direct
  reject actions (`research.observation_reject` / `research.claim_reject`) were added beside
  them, so R3 lands fifteen actions rather than the twelve listed below.
- The interpretation ceiling is configuration: the effective ceiling is the ceiling of the
  project's pinned `research_profile_version` (`definition.interpretation_ceiling`, default
  `machine_proposed` when unpinned), hard-capped at `machine_proposed` while the legal-governance
  authority seat is vacant. The seat is the tenant's open/active position holding the allowed
  `research.interpretation_accept` authority row. `research.claim_accept` refuses an above-ceiling
  claim at request time (`409 interpretation_ceiling`) and re-checks inside the effect; above
  `machine_proposed`, the deciding human must be a seated holder of the authority
  (`403 interpretation_authority_required`).
- Expert assertions carry `assertion_basis = 'expert_assertion'` with a required `basis_text`;
  they need no evidence link, are accepted only through the human-only gate, and the trace
  reports them with `resolvable: false`.
- `research.evidence_capture` resolves the pinned `content_hash` server-side (document bytes >
  bibliographic record > passage content > source identity; a document without a hash is refused
  `422 evidence_document_without_hash`) and snapshots the linked research source's rights.
- `research.claim_trace` walks claim → evidence → target → hash and returns the reverse claims
  citing the same evidence; a non-expert claim with no resolvable evidence is refused
  (`422 claim_unresolved_evidence`).
- Migration `0249_research_evidence.sql`: `research_evidence`, `research_observation`,
  `research_claim`, `research_claim_evidence`; forced RLS; immutable content with lifecycle-only
  UPDATE grants and immutability triggers; `research_claim_evidence` insert-only while the claim
  is `proposed`; the `(tenant_id, id)` unique target on `source_passage`.

**Objective.** Every accepted observation and claim resolves to an immutable source version and an
exact, hash-pinned evidence location.

- Migration: `research_source`, `research_evidence`, `research_observation`, `research_claim`,
  `research_claim_evidence`.
- Actions: `research.source_register`, `research.evidence_capture|get|list`,
  `research.observation_propose|accept|reject|list`,
  `research.claim_propose|link_evidence|accept|list|trace`.
- `research_source` carries external ids in `meta`, title/authors/year/kind, rights/licence class,
  origin; `research_evidence` carries source, document, optional passage, locator text/selector,
  quote, content hash and a rights snapshot.
- Observation/claim states: `proposed → accepted | rejected | superseded`; acceptance is an
  `approval` row (human by default); accepted rows are append-only and correction supersedes.
- `research.claim_accept` enforces the interpretation ceiling: with no seated legal-governance
  owner, `interpretation_state` above `machine_proposed` is refused
  (`409 interpretation_ceiling`).
- `research.claim_trace` walks claim → evidence → source → document → hash in both directions and
  refuses a claim with no resolvable evidence (unless `expert_assertion` is recorded).

**Acceptance.**
- `@verify=R3.1` a claim with a locator resolves to the exact document hash; a claim without one is
  refused unless it is an expert assertion.
- `@verify=R3.2` a machine-proposed observation is not accepted without an approval decision; the
  decision row names the decider and `decided_by_kind`.
- `@verify=R3.3` a legal interpretation above `machine_proposed` is refused while the seat is
  vacant, and accepted once a seated holder with the authority decides.
- `@verify=R3.4` accepted rows cannot be edited; a correction creates a superseding version.

## R4 — Screening (PRISMA)

**Status (2026-12-22): implemented on `lane/research-capability` locally (migration
`0250_research_screening.sql`, store `research_screening.rs` + `research_dedupe.rs`, fourteen
actions in `crates/actions/src/research.rs`, `crates/store/tests/research_screening.rs`
`@verify=R4.1`–`R4.4`); static gates green; compile-time validation deferred (see
`NEXT-SESSION.md`).** Scope decisions (owner, 2026-12-22) and re-scope taken at pickup:

- Reviewer is the seat (`reviewer_position_id`) plus the acting member (`decided_by_user_id`,
  `decided_by_kind`); a human decision requires the actor to hold the seat
  (`position.holder_user_id`, status open/active); the adjudicator seat must differ from every
  reviewer seat of the item.
- Assignments live in `research_screening_assignment` (dedicated table, not a board task).
- Auto-exclusion lives in `research_screening_policy` (protocol-scoped, else the tenant default):
  validation set, error thresholds, monitoring/stopping rule, verification policy and the
  reversible-audit flag; `draft -> active -> revoked`; absent/off by default. `screen_decide` by a
  machine actor admits only an `exclude` under an active policy (recording `screening_policy_id`);
  `include`/`maybe` are always human (`409 screening_human_required`).
- Extras pulled into R4 per the owner: `research.screen_complete` (human-only
  `research.screening.complete` gate on `research_protocol_version/<id>`; refuses while an
  assignment is undecided or a conflict is open; the effect recomputes the flow and writes the
  one immutable `research_screening_result`, which freezes assign/decide/unblind/adjudicate and
  dedupe writes at the store and by trigger); `research.screen_score` (proposal-only score row,
  never a decision); the dedupe port (`research.dedupe_cluster`, `research.dedupe_resolve`,
  `research.dedupe_list`; clusters proposed, resolutions append-only with supersession;
  `merge` removes non-survivor members from the active flow population).
- Re-scope beyond the planned five actions: `research.screen_decisions` (blinded read),
  `research.screen_unblind` (explicit unblinding to the adjudicator seat), `research.screen_policy_set`
  and `research.screen_policy_get`, plus the four extras — fourteen actions total.
- Blinding is enforced on the read actions (`screen_decisions`, `screen_conflicts`): another
  seat's decision is redacted (`blinded: true`) until the item's conflict is unblinded or
  adjudicated, or the screening is complete. Flow is not gated by blinding (deliberate
  simplification; no L6 aggregate gate).

**Objective.** Protocol-locked, blinded screening with conflict adjudication and computed flow
counts; automatic exclusion off by default.

- Migration: `research_screening_decision`, `research_screening_conflict` (+ assignments if a
  separate table is needed; otherwise assignment is a card assigned to the reviewer seat).
- Actions: `research.screen_assign|decide|conflicts|adjudicate|flow`.
- Decisions carry protocol version, source, stage (`title_abstract|full_text`), decision
  (`include|exclude|maybe`), reason, reviewer, blinded round; a conflict is unblinded and
  adjudicated by a different seat.
- `research.flow` computes PRISMA identification → screened → included counts from rows; nothing
  stored as a mutable flag.
- Auto-exclusion is a tenant policy row (locked validation set, error thresholds, monitoring and
  stopping rule, verification policy, reversible audit trail); default off; an LLM may rank/propose
  (`research.screen_score`) but never writes an exclusion decision.
- Reuse `apps/scientific` evidence-review semantics; the app is kept and enhanced, never retired
  (owner decision 2026-12-22 — see `SCIENTIFIC-COMPAT.md`) until its
  contract is retired.

**Acceptance.**
- `@verify=R4.1` a blinded decision does not reveal the other reviewer's decision until conflict
  unblinding; adjudication by the same seat is refused.
- `@verify=R4.2` `research.flow` counts equal the decision rows for the protocol version and
  rebuild identically.
- `@verify=R4.3` with auto-exclusion off (default) no machine action can write an exclude decision.
- `@verify=R4.4` enabling auto-exclusion without the policy fields is refused.

## R5 — Analysis and manifest

**Status (2026-12-22): implemented on `lane/research-capability` locally (migration
`0251_research_analysis.sql`, store `research_analysis.rs`, five actions in
`crates/actions/src/research.rs`, `crates/store/tests/research_analysis.rs`
`@verify=R5.1`–`R5.3`); static gates green; compile-time validation deferred (see
`NEXT-SESSION.md`).** Owner decisions (2026-12-22) and re-scope taken at pickup:

- **Stats executor:** `research.analysis_run` calls the `conveyor_scientific::stats` library
  (`meta_analysis`, `confidence_interval`, `trend`) in-process (a new `conveyor-actions` edge to
  `apps/scientific`, like `conveyor-media`), deterministic and offline; engine
  `conveyor-scientific` + crate version recorded, seed 42 recorded for the bootstrap interval.
- **Verification executors wired now:** `scientific_formal.translate|verify` and
  `lean4.check|prove` are invoked live through the engine (`ctx.pool` → `crate::invoke::invoke`,
  `Authority::Internal`, the `approvals.decide` pattern); the `action_invocation` id is recorded
  on the run. An unconfigured backend or absent pool is a typed `503
  analysis_executor_unavailable` and stores no run. `scientific_sandbox` is dropped (no such
  action exists, ADR 0006 §4).
- **Tolerance:** per-method default (stats: relative 1e-9, absolute 1e-12; formal/Lean 4: exact
  0/0) carried in the spec, overridable per bound, part of the spec canonical hash and recorded
  in the manifest. `values_within_tolerance` is the comparison rule.
- **`research.snapshot_verify`:** full snapshot — result document content hash and body sha256,
  spec hash recomputed, manifest hash recomputed, every manifest input hash re-resolved, every
  recorded engine invocation id and approval status re-checked; any failure is `409
  snapshot_hash_mismatch`. Plus external re-fetch of input `document` rows whose `external_ref`
  is http(s) through the webscraper transport (`unchanged | drifted | unavailable |
  not_checked`), recorded in the response, never a silent pass; the call is read-only.
- Content-addressed spec: unique `(tenant_id, project_id, canonical_hash)`; identical content
  resolves to the same spec row; a changed parameter/tolerance/input is a new spec. Runs are
  append-only; the manifest excludes run id, timestamps, actor and durations (R5.1) and records
  `tools[].action` + parameters hash (the invocation ids live on the run row, not the hash).
- Re-scope: `manifest_build` is a read action (assembles from rows, reports a mismatch, never
  overwrites); `analysis_list` is folded into `analysis_get` (`run_id` | `spec_id` | list filter
  `project_id`, `limit`); `result_hash` is the sha256 of the stored canonical result body.

**Objective.** Analysis specs and runs are pinned, reproducible and manifest-recorded.

- Migration: `research_analysis_spec`, `research_analysis_run`.
- Actions: `research.analysis_spec|run|get`, `research.manifest_build`, `research.snapshot_verify`.
- `analysis_run` runs the statistics methods in-process through `conveyor_scientific::stats`
  (engine recorded as `conveyor-scientific`; `scientific_stats.*` actions are not invoked through
  the broker) and invokes `scientific_formal.translate|verify` / `lean4.check|prove` through the
  action engine; there is no sandbox engine (see the re-scope above); result is a hash-pinned
  `document`; manifest jsonb records inputs/params hashes, method/engine/version/seed/tolerances,
  proposal/prompt versions, the environment block (app commit/image, OS, BLAS, hardware class),
  rights and approvals.
- `research.manifest_build` assembles the manifest from the spec/run rows, the pinned ledger
  context and the run's recorded `action_invocation` ids (not a projection over `tool_call` /
  `inference_call`); `research.snapshot_verify` verifies hashes and returns
  `409 snapshot_hash_mismatch` on drift.

**Acceptance.**
- `@verify=R5.1` a run with identical spec inputs and parameters produces the same manifest hash
  and result hash within the method tolerance.
- `@verify=R5.2` changing a parameter creates a new spec hash and a new run; the old run remains
  readable and pinned.
- `@verify=R5.3` a result document whose hash does not match the manifest fails
  `research.snapshot_verify`.

## R6 — Output and publication

**Status (2026-12-22): implemented on `lane/research-capability` locally (migration
`0252_research_output.sql`, store `research_output.rs`, four actions in
`crates/actions/src/research.rs`, `crates/store/tests/research_output.rs`
`@verify=R6.1`–`R6.3`); static gates green; compile-time validation deferred (see
`NEXT-SESSION.md`).** Owner decisions (2026-12-22) and re-scope taken at pickup:

- **Templates:** a built-in report renderer in code; a named template in the project's pinned
  `research_profile_version.definition.templates` (title, locale, headings, labels) overrides
  the built-in headings/labels. `output_prepare` takes `template_name` (default `default`); the
  resolved template object and its hash are pinned in the snapshot. A named template without a
  pinned profile, or a name the pinned profile does not declare, is refused.
- **Snapshot:** `output_prepare` takes `protocol_version_id` (the protocol anchors the project),
  optional `corpus_version_id` (must be sealed), `claim_ids`, `observation_ids` and
  `analysis_run_ids`; omitted lists default to all accepted claims / observations and all
  analysis runs of the protocol version. Explicit ids are validated (claim/observation
  `accepted`, run belongs to the project and protocol version); a non-accepted claim or
  observation is `UnresolvedClaim` / `UnresolvedObservation` naming its id. The snapshot is
  content-addressed: unique `(tenant_id, project_id, snapshot_hash)` with the template identity
  folded into the snapshot.
- **Gate:** always human-only (`research.output.publish`, added to the approval store's
  human-only list; effect in `apply_research_gate_effect_tx`). When the project's pinned
  profile sets `publication.dual_control = true`, the gate requires two distinct human
  approvals (`required_decisions = 2`).
- **Formats:** JSON (canonical artifact), HTML and CSV, three hash-pinned `document` rows;
  `artifact_hash` is the JSON document's content hash; the manifest records the three document
  hashes, the snapshot, the template identity and the pinned approval statuses.
- **Extra beyond the four planned actions:** `research.output_get` lists with `project_id` /
  `status` / `limit` filters (no separate `output_list`).
- `governed_asset.kind` widened by `publication` (also `AssetKind::Publication` in the domain);
  publication moves the asset draft -> in_review -> approved through the governance store.

**Objective.** Approved snapshots compile into hash-pinned outputs behind a publication gate.

- Migration: `research_output` (input snapshot refs, template version, document id, governed asset
  id, gate approval).
- Actions: `research.output_prepare|compile|publish|get`.
- Compilation pins protocol version + corpus version + accepted claims/observations + analysis runs
  and renders HTML/JSON/CSV under a template into a `document` + `governed_asset(kind='publication')`.
- `research.output_publish` is a gate (approval; default human; dual control where the profile sets
  it); the output records the producer's numbers and never recomputes them.

**Acceptance.**
- `@verify=R6.1` compiling from a snapshot with an unresolved claim refuses with the claim id.
- `@verify=R6.2` a published output's document hash equals the manifest's artifact hash.
- `@verify=R6.3` publication without a passing approval decision is refused.

## R7 — Legal research profile (gated)

**Status (2026-12-22): implemented on `lane/research-capability` locally (migration
`0253_research_terminology_mapping.sql`, store `research_terminology_mapping.rs` + `research_denylist.rs`, three
actions in `crates/actions/src/research.rs`, `crates/store/tests/research_legal.rs`
`@verify=R7.1`–`R7.3`); static gates green; compile-time validation deferred (see
`NEXT-SESSION.md`).** Owner decisions (2026-12-22) and re-scope taken at pickup:

- **Mapping store:** a separate `research_terminology_mapping` table, 1:1 with a
  `research_claim(kind='mapping')` (`UNIQUE (tenant_id, claim_id)`), append-only (grants +
  trigger), forced RLS. No state column: the mapping's state is its claim's state, the
  reviewer is the claim's `accepted_by` and the approval is `claim.approval_id`. The table name
  `research_mapping` stays on the denylist.
- **Actions:** `research.mapping_propose` (one transaction: the mapping claim + the structured
  row; the project is resolved from the protocol version), `research.mapping_accept` (opens the
  existing human-only `research.claim.accept` gate on the mapping claim — no new gate) and
  `research.mapping_list` (filter `project_id`, `claim_state`, `relation`, `limit`).
  `research.claim_propose` refuses `kind='mapping'` (`422 mapping_requires_mapping_propose`).
- **Denylist:** `crates/store/src/research_denylist.rs` holds the six tokens
  (`research_normative_work`, `research_normative_edition`, `research_recommendation`,
  `research_regulatory_provision`, `research_regulatory_effect`, `research_mapping`);
  `crates/actions-derive` emits `conveyor_actions::research_deny_guard(&input)` for **every**
  `research.*` action before deserialisation, which refuses a denied identifier in any key or
  string value (`422 regulatory_model_denied`, naming the token and path). The contract test
  scans migrations, the research action source and the data-architecture catalogue.
- **Legal profile:** `seed_legal_research_profile(pool, tenant)` in `seed_organisation.rs`
  (idempotent; `migrate --legal-research-profile --tenant <slug>`) creates profile
  `legal-research` v1 active: source kinds, claim kinds, interpretation states,
  `interpretation_ceiling: "authoritative"` (the vacancy rule caps the effective ceiling at
  `machine_proposed` until a seated holder exists), mapping relations/methods/confidence
  range, rights, retention, publication dual control and a default template.

**Objective.** Legal research uses the same kernel under the interpretation ceiling; the canonical
regulatory model stays behind the ADR + legal-governance gate.

- Profile `legal-research` over `research_profile`: legal source kinds, claim kinds
  (`finding`, `interpretation`, `mapping`), interpretation states, terminology mapping schema,
  retention/rights policy.
- Ordinary legal sources (statutes, regulations, guidelines) captured as `research_source` +
  `research_evidence` + `document` now (allowed throughout).
- `research.mapping_propose|accept` over `research_claim(kind='mapping')` with mapping relations
  `exact|broader|narrower|related|not_equivalent`, method, confidence, reviewer.
- **Gate:** no canonical regulatory table/API/event/schema/migration/activation is created until
  the regulatory ADR is accepted by the architecture owner and a seated legal-governance owner; the
  denylist is enforced by an action refusal and a contract test. Design of
  `research_normative_work`/`research_normative_edition`/`research_recommendation`/
  `research_regulatory_provision`/`research_regulatory_effect` stays in README §4.3 item 10 only.
- `legal_governance_owner` seat appointment and ADR signatures are human acts; the session prepares
  evidence and never signs.

**Acceptance.**
- `@verify=R7.1` a legal interpretation claim above `machine_proposed` is refused with
  `409 interpretation_ceiling` until a seated holder decides it.
- `@verify=R7.2` an ordinary regulation PDF captures as source + document + evidence with no
  canonical regulatory row created (the DM-AT-18 positive control).
- `@verify=R7.3` a regulatory denylist token in an action input or profile schema is refused.

## R8 — Research tools (new toolkits)

**Status (2026-12-22): implemented on `lane/research-capability` locally (migration
`0254_research_tools.sql`, store `research_tooling.rs`, six actions in
`crates/actions/src/research.rs`, `seed/toolkits/research.json` bound to all ten tools,
`crates/store/tests/research_tools.rs` `@verify=R8.3` and the R8.1/R8.2 checks in
`crates/actions/tests/research_tools.rs`); static gates green; compile-time validation deferred
(see `NEXT-SESSION.md`).** Owner decisions (2026-12-22): all six new tools plus the toolkit in one
slice; three append-only proposal tables; LLM drafting both modes via an input flag
(`generate`); lookups reuse existing actions through in-process invoke with typed
`unavailable`/`not_found`. The toolkit is `destination: internal`, status `draft` — the live
probe and one live-call receipt (`tool_call`) are recorded at the publication step once
deployment answers.

**Objective.** The new tools exist as toolkits/tools with closed schemas, effect classes and
probes, through the broker where external.

- Toolkits: `research` (composites + internal reads) and additions to `discovery`/`scientific`.
- Tools: `research.source_resolve`, `research.source_capture`, `research.search_strategy`,
  `research.extract_propose`, `research.screen_score`, `research.appraise_draft`,
  `research.citation_verify`, `research.dedupe_cluster`, `research.manifest_build`,
  `research.snapshot_verify`.
- Reuse without rebuild: `discovery.*`, `research.web_capture|papers_search|media_search|
  media_transcript|repo_read|repo_snapshot|artifact_lookup`, `webscraper.*`,
  `media_discovery.*`, `scientific_stats.*`, `scientific_formal.*`, `lean4.*`, strata
  `knowledge.query` (retrieval) and `documents.ingest` (the `strata_ingest` handoff),
  `documents.*`, `memory.*`, `sources.*`.
- Each tool has a probe and one live call before `published`; typed absences (`unavailable`,
  `not_found`) are distinct from an empty success.

**Acceptance.**
- `@verify=R8.1` each new tool declares a closed input schema and an effect class; a probe and one
  live call are recorded in `tool_call`.
- `@verify=R8.2` an unavailable backend returns a typed `unavailable`, never an empty collection.
- `@verify=R8.3` `research.extract_propose` and `research.screen_score` return proposals only and
  cannot write accepted rows.

## R9 — Consumers and profiles

**Objective.** Business, AHTAPol and CS use the one kernel through profiles, not forks.
Owner decision (2026-12-22): blogs, videos and other artefacts are *outputs* of research, so the
blog evidence ledger (0167) is **not** unified with the research ledger and is out of R9. The
`apps/scientific` evidence-review family is **kept and enhanced**, never retired; its contract is
mapped onto the research primitives in `SCIENTIFIC-COMPAT.md` and the gap list there is the R9-B
extension work.

- Business: `strategy_claim` cites accepted `research_claim`/`research_evidence` through the
  append-only `strategy_claim_research` link table (0255); a `business-research` profile for
  strategy/marketing/sales.
- AHTAPol: `ahtapol-hta` profile (PICOTS, PRISMA, RoB, GRADE, AGREE, economics, Polish report
  templates, terminology, bilingual review, sign-off gates); the `apps/scientific` evidence-review
  contract compatibility map (`SCIENTIFIC-COMPAT.md`) and its extension work.
- CS: `cs-research` profile (literature, experiments, formal verification via lean4, repos via
  `research.repo_*`).

**Status (2026-12-22):** **R9-A** implemented and committed locally — the three seeded profiles
(`business-research`, `ahtapol-hta`, `cs-research`; `migrate --research-profiles --tenant <slug>`),
the `strategy_claim_research` link table and `strategy.claim_research` /
`strategy.claim_cite_research` (R9.1–R9.3 tests). **R9-B** implemented and committed locally —
the `apps/scientific` evidence-review compatibility primitives (migration
`0256_research_compat.sql`, store `research_compat.rs`, six actions in
`crates/actions/src/research.rs`, tests `crates/store/tests/research_compat.rs` and
`crates/actions/tests/research_compat.rs`): the reviewer queue/stage projection
(`research.screen_queue`), bulk import + quarantine (`research.import_create`, `import_get`,
`quarantine_list`) and the sealed export bundle over a published output
(`research.output_export`, `export_verify`); the `ahtapol-hta` profile's `screening.decisions`
covers the app's closed decision vocabulary; `SCIENTIFIC-COMPAT.md` marks the lifecycle and
review-jobs rows `app-only by design` (owner decision 2026-12-22: `apps/scientific` owns the
review lifecycle; no HTTP client couples the two apps).

**Acceptance.**
- `@verify=R9.1` two substantively different profiles (e.g. `ahtapol-hta` and `business-research`)
  run on the same primitives without a code branch on profile name.
- `@verify=R9.2` a project pinned to a profile version stays reproducible after a newer profile is
  released.
- `@verify=R9.3` a strategy claim citing an unaccepted research claim is refused.
- `@verify=R9.4` the queue/stage projection reports per-seat pending/decided counts and blinds
  another seat's decision content.
- `@verify=R9.5` a mixed import batch imports valid records as `research_source` rows and
  quarantines invalid records with a closed-set reason; the tables are append-only and
  tenant-isolated.
- `@verify=R9.6` an export of a published output pins a bundle hash and verifies; drift is
  reported and an unpublished output is refused.

## R10 — Surfaces (web and Gemba Walk)

**Status (2026-12-22): implemented on `lane/research-capability`, committed locally; static gates
green; compile/browser validation deferred (see `NEXT-SESSION.md`).** Owner decisions at pickup:
six top-level console routes at R10 (not a tabbed `/research`; seven with the R16 `/research/business`); a new **research room** on existing floor
T1 (no new building level); all `research.*` actions named explicitly in the walk screen
catalog (77 at R10; 98 at R20-L) — none left to the generic console. Re-scope: the research room is a ninth room in
`ROOMS` (`scripts/build-walk-coverage.py`), the walk-world home room on T1
(`crates/walk-world/data/building.json`), a game room on level 3 (T1) in
`crates/walk-game/data/building.json`, six rooms on T1 in `apps/web/src/status.rs` (`BUILDING`) and
a `Research` `NAV` group; the census re-freeze added six routes (`/research/protocols`,
`/research/corpus`, `/research/screening`, `/research/evidence`, `/research/analysis`,
`/research/outputs`) and the 71 actions since R1 (census 1200 → 1271 actions). Console screens
live in `apps/web/src/screens/research.rs`; the walk porting client adds
`apps/walk/src/destinations/research-*.js`, `router/routes/research.js` and
`features/research.feature`; specs `apps/web/e2e/research.spec.ts` and
`apps/walk/e2e/research/research.spec.ts`. Deferred to the deep-validation step: the served-spec
lock regeneration, the `walk-action-map.json` grants for the research scenarios and
`walk-grounding-check.py --actions` (the lock still carries only the 8 pre-existing `research.*`
actions).

**Objective.** Research work is visible and drivable in the operator UI and the game UI through the
existing contract; no new building level.

- `apps/web` destinations: research protocol, corpus, screening queue, evidence/claim trace,
  analysis runs, outputs; routes added to the census and Playwright specs.
- Gemba Walk: research rooms map to existing rooms (knowledge & sources on Strategic 1,
  procedures/authoring on Tactical 1, programme/plan/execution, tools, decisions/meetings); role
  presets assume research jobs; no new action outside the registry.

**Acceptance.**
- `@verify=R10.1` every research action is reachable and schema-rendered in the walk parity
  instrument — every `research.*` action (109 at R20-R) is named explicitly in the seven research
  screens of `crates/walk-game/data/screens.json` (asserted natively by
  `crates/walk-game/tests/research_catalog.rs` and statically by
  `python3 scripts/build-walk-coverage.py --check --game`, gaps 0).
- `@verify=R10.2` a claim trace renders claim → evidence → source → document hash in the web UI —
  `/research/evidence?claim=<id>` renders `research.claim_trace` (claim, evidence link, source,
  document id and document hash) in `apps/web/src/screens/research.rs`; the spec
  `apps/web/e2e/research.spec.ts` asserts it.

---

## R11 — Research governance (board, standing forum, RACI accountable on protocol acceptance)

**Status (2026-12-22): implemented on `lane/research-capability`, committed locally; static gates
green; `conveyor-store` / `conveyor-actions` / `conveyor-actions-derive` compile under
`clippy --all-targets -D warnings`; the new tests are compiled but not run (see
`NEXT-SESSION.md`).** Owner decision at pickup: seed AND enforce the RACI `A` on protocol
acceptance — a vacant or unassigned accountable blocks with a typed error. `research:*` scopes
were already added in R2 (`Scope::ResearchRead | ResearchWrite`), so no scope work remains.

- `seed/organisation.json` — the research governance department gains the `research_lead` seat
  (authority `research.protocol_lock`, decision class `approve`) and the
  `research_governance_owner` seat; the legal-governance seat stays vacant.
- `crates/store/src/seed_organisation.rs` — `seed_research_governance` (idempotent, runs when the
  research industry template is installed): standing `meeting_type` `research_governance_review`
  (decision rule `chair`, quorum 1), `governance_body` `research_governance_board` (kind
  `other`, created `draft` — a seed never activates a board or writes an approval — bound to the
  forum type through `meeting_type_key`), and the RACI `A` over the research governance
  department naming the `research_lead` seat.
- `crates/store/src/research_protocol.rs` — `accountable_holder_tx` / `ProtocolAccountable`
  (`NotAnchored | Missing | Vacant | Held(Uuid)`): a protocol with no project anchor, a project
  with no RACI `A`, a closed or vacant `A` seat, and a seated holder.
- `crates/actions/src/research.rs` — `research.protocol_lock` refuses `409
  research_accountable_missing` (protocol unanchored or project without an `A`), `409
  position_vacant`, `409 research_accountable_is_requester` (the accountable holder cannot
  request their own protocol's lock); the `research.protocol.lock` gate effect re-checks at
  decide time and admits only the accountable holder's approval (`409
  research_accountable_required`), so a seat that moved after the request refuses the old
  holder.

**Acceptance.**
- `@verify=R11.1` seeding the research industry template installs the board (draft, bound forum
  type), the active standing meeting type and the RACI `A` over the research governance
  department (the research lead seat, holding the `research.protocol_lock` authority) idempotently; the legal
  seat stays vacant — `crates/store/tests/research_governance.rs`
  (`the_research_governance_board_seeds_once_and_idempotently`).
- `@verify=R11.2` the accountable lookup reports `NotAnchored`, `Missing`, `Vacant` (vacant or
  closed seat) and `Held(user)` — `the_protocol_accountable_lookup_reports_missing_vacant_and_held`.
- `@verify=R11.3` a `research.protocol_lock` request without a seated accountable is refused
  with its typed 409, and only the seated accountable holder's `approvals.decide` locks the
  version — `crates/actions/tests/research_governance.rs`
  (`a_protocol_lock_needs_a_seated_accountable_who_is_not_the_requester`).

---

## R12 — Orchestration, consumer activation and evidence-review compat

**Status (2026-12-23): implemented on `lane/research-capability` (R12-A, R12-B, R12-C and the
docs committed locally); static gates green; compile-time validation deferred (see
`NEXT-SESSION.md`).** Owner decisions at pickup: ship all three parts in one slice; the four
remaining `partial` evidence-review families close on the kernel side with two new append-only
tables and seven kernel actions (stage projection, snapshot create/get/list, dedupe run/list and
the object revise gate); consumer activation is one idempotent tenant command.

- **R12-A orchestration.** `seed/catalogue.json` gains eight research phase card types
  (`research_protocol`, `research_corpus_curation`, `research_screening`, `research_extraction`,
  `research_appraisal`, `research_synthesis`, `research_analysis_run`, `research_publication`)
  added to the `research` project type's `card_types` and lane-flow matrix (card types 87 → 95);
  eight research phase type files
  `seed/processes/types/research_{protocol,corpus_curation,screening,extraction,appraisal,synthesis,analysis_run,publication}.yaml`
  carry four-stage processes and SOPs
  stating the kernel gate/evidence rules (process catalogue 292 → 324 processes, 73 → 81 type
  files); `seed/processes/maps.yaml` gains the `research` process map with the project type's
  nine phases in order (`protocol → corpus → screening → extraction → appraisal → synthesis →
  analysis → publication → close`; maps 3 → 4); `seed/organisation.json` research jobs gain
  `research.*` grants; test `crates/store/tests/research_orchestration.rs` (`@verify=R12.1`).
- **R12-B consumer activation.** `crates/store/src/seed_organisation.rs` gains the four research
  consumer specs (`business`, `ahtapol`, `cs`, `legal`) and `seed_research_activation(pool,
  tenant_slug, consumer)` — installs the research organisation template and the consumer
  profile, creates the starter research project pinned to the active profile version, its
  anchored starter protocol version 1 and the project's RACI `A` naming the vacant
  `research_lead` seat, idempotently (a second run creates nothing); CLI
  `migrate --research-activation --tenant <slug> --research-consumer <business|ahtapol|cs|legal>`
  in `apps/server/src/main.rs`; test `crates/store/tests/research_activation.rs`
  (`@verify=R12.2`).
- **R12-C evidence-review compat gaps.** Migration `0257_research_compat_gaps.sql` adds the
  append-only, forced-RLS, tenant-scoped `research_evidence_snapshot` and `research_dedupe_run`
  (tables 341 → 343; ledger 249 "research compat gaps"; runtime grants revoke UPDATE/DELETE);
  store helpers in `crates/store/src/research_compat.rs` (`screen_stages_tx`,
  `evidence_snapshot_manifest_tx`/`evidence_snapshot_create_tx`/`evidence_snapshot_get_tx`/
  `evidence_snapshot_list_tx`, `dedupe_run_create_tx`/`dedupe_run_list_tx`); seven actions in
  `crates/actions/src/research.rs` (registry 1271 → 1278): `research.screen_stages`,
  `research.evidence_snapshot`, `research.evidence_snapshot_get`,
  `research.evidence_snapshot_list`, `research.dedupe_run`, `research.dedupe_runs`,
  `research.object_revise`; walk-game `screens.json` / `research_catalog.rs` name all 84
  research actions (77 → 84), `apps/walk` destinations and `apps/web` research screens gain the
  new controls, census re-frozen (actions 1278 at R12); `SCIENTIFIC-COMPAT.md` rows `stages`,
  `research-objects`, `evidence-snapshots` and `deduplication-runs` move to `covered`; store and
  action tests `@verify=R12.3`.

**Acceptance.**
- `@verify=R12.1` the `research` project type declares one card type per phase, each card type
  ships a valid four-process type file whose agent actions are registered, the manifest carries
  all four processes, and the `research` process map repeats the project type's nine phases in
  order — `crates/store/tests/research_orchestration.rs`.
- `@verify=R12.2` activating a consumer (`business | ahtapol | cs | legal`) in a tenant installs
  the research organisation template and the consumer's profile, creates the starter research
  project pinned to the active profile version, its anchored starter protocol version 1 and the
  RACI `A` naming the vacant `research_lead` seat — idempotently; an unknown consumer key is
  refused and names no tenant rows — `crates/store/tests/research_activation.rs`.
- `@verify=R12.3` the evidence-review compat actions close the remaining four partial families:
  `research.screen_stages` returns per-stage counts and completion, `research.evidence_snapshot`
  pins the accepted evidence spine by content hash and reads back, `research.dedupe_run` records
  an append-only pass over a protocol version, and `research.object_revise` supersedes an
  accepted observation or claim only through its human-only gate —
  `crates/store/tests/research_compat.rs` + `crates/actions/tests/research_compat.rs`.

---

## R13 — Capability packs, search execution, wider analysis engines, profile schemas

**Status (2026-12-23): R13-A, R13-B, R13-C and R13-D implemented on `lane/research-capability`,
committed locally; static gates green; compile and targeted Postgres tests run locally (see
`NEXT-SESSION.md`).** Owner decisions at pickup: all four R13 slices; local compile + tests
authorized; `origin/main` merged into the lane first (research migrations renumbered 0247–0260
over main's 0239–0246).

- **R13-A capability packs** — migration `0258_research_packs.sql` adds the append-only,
  forced-RLS `research_pack` (tenant key unique, no edit/uninstall); `crates/store/src/research_pack.rs`
  carries the seven built-in packs (`systematic-review`, `evidence-synthesis`, `appraisal`,
  `decision-modelling`, `health-economics`, `guideline-intelligence`, `terminology-mapping`);
  `research.pack_install|pack_get|pack_list` (registry 1333 → 1336);
  `seed_research_activation` installs the consumer profile's `enabled_packs` idempotently.
- **R13-B search execution loop** — migration `0259_research_search_run.sql` adds the
  append-only, forced-RLS `research_search_run`; `crates/store/src/research_search.rs`;
  `research.search_run|search_run_get|search_runs` (registry 1336 → 1339); `research.search_run`
  executes every query of a recorded strategy through `discovery.search`
  (in-process invoke), records per-query summaries (hits, totals, queried/failed adapters,
  candidates, resolved source ids), registers deduplicated `research_source` rows (bounded 100)
  with the discovery origin stamp, and reports a typed `503 discovery_unavailable` writing
  nothing; `research.search_run_get|search_runs` read the runs back.
- **R13-C wider analysis engines** — migration `0260_research_analysis_methods.sql` widens the
  `research_analysis_spec.method` CHECK (expand-only) to eleven methods: + `diagnostic_accuracy`,
  `decision_tree`, `markov_cohort`, `experiment`, all deterministic in-process engines of
  `research.analysis_run` (`conveyor-scientific`).
- **R13-D profile schema completeness** — all four seeded profiles declare `question`,
  `eligibility`, `extraction.schemas`, `appraisal.schemas`, `outcome`, `allowed_transitions`,
  `gates`, `enabled_packs`, `enabled_methods` and (where relevant) `terminology_bindings`;
  `research_profile::validate_extraction_fields` / `check_appraisal_framework` hold
  `research.extract_propose` and `research.appraise_draft` to the pinned profile's schema
  (422 on a missing/mistyped/undeclared field, unknown schema key or undeclared framework;
  unpinned projects keep the kernel vocabularies).

Fresh-Postgres migration run fixes: three automatic constraint-name collisions in the lane's
migrations (0249 `research_observation_state_check`, 0252 `research_output_documents_check`,
0256 `research_import_record_quarantine_reason_check`) and the seeded `position_authority`
action `research.protocol_lock` (the CHECK admits one dot).

**Acceptance.**
- `@verify=R13.1` a capability pack installs by key from the built-in catalogue idempotently
  (a second install creates nothing), reads back by key and lists newest first; an unknown key
  is refused; the row is tenant-RLS-scoped and append-only — `crates/store/tests/research_pack.rs`,
  `crates/actions/tests/research_pack.rs`; activating a consumer installs its enabled packs once
  — `crates/store/tests/research_activation.rs` (`activation_installs_the_enabled_packs_once`).
- `@verify=R13.2` `research.search_run` executes a recorded strategy against the discovery
  service, records an append-only run with per-query summaries, registers deduplicated
  `research_source` rows and reports a typed `503 discovery_unavailable` writing nothing —
  `crates/store/tests/research_search.rs`, `crates/actions/tests/research_search.rs`.
- `@verify=R13.3` the four wider analysis engines run in-process deterministically: the result
  document carries the expected figures and a re-run produces the same result hash and manifest
  hash — `crates/store/tests/research_analysis.rs` (vocabulary),
  `crates/actions/tests/research_analysis_engines.rs`.
- `@verify=R13.4` the four seeded profiles declare the complete solution-profile surface
  (question/eligibility/extraction/appraisal/outcome schemas, transitions, gates, packs,
  methods), every enabled pack and method resolves, and the extraction-schema / appraisal
  validators refuse mismatches — `crates/store/tests/research_profiles.rs`,
  `crates/actions/tests/research_profile_schema.rs`.

**Post-implementation audit (2026-12-23).** Three fresh read-only audits (R13 additions, the
R1–R12 lane code, surfaces/docs) were run; the confirmed defects were fixed in the same slice:
`ToolInvoke::Failed` carries the action error status so a discovery 4xx surfaces as `422
discovery_refused` (503 only for a backend outage); `discovery.search` works are identified by
doi/pmid/arxiv/openalex/s2 and every identifier is probed for dedupe, and the strategy's
`databases` default the adapters searched; the search-strategy query vocabulary is validated at
record time (1–25 executable queries) and per-query sources are capped; generation prompts carry
the pinned profile's schema summary and appraisal judgements are validated against the pinned
profile's appraisal schema; decision-tree/Markov outputs are guarded for finiteness and
`cycle_length ≤ 1000`; profile seeding refreshes a stale active version; the validators refuse an
empty/malformed framework list and a closed empty schema; `research.dedupe_resolve` is
human-only (and removed from the corpus-curation process agent); department lookups are scoped
by industry (a cross-template test installs research over HTA); an analysis spec's protocol
version must belong to its project; one shared `source_identity_hash` serves the evidence spine
and the corpus seal; the screening policy CHECK requires the four policy fields when active and
the conflict trigger enforces the state machine and freezes the unblinding record; seed grants
use the read ceiling for `manifest_build`/`snapshot_verify`; list/read input limits and status
vocabularies are validated; the evidence/output tests open a fresh transaction per refused
probe; the migration/module `research_mapping` was renamed
`research_terminology_mapping` (the denied token) and `check-data-architecture.py` now honours
auto-named inline `DROP CONSTRAINT`; the walk action map carries grants for the 82 research
actions; the stale migration numbers and counters in docs were corrected.

---

## R14 — Business consumer wiring, AHTAPol healthcare depth, legal inside the gate

**Status (2026-12-23): R14-A, R14-B and R14-C implemented on `lane/research-capability`,
committed locally; static gates green; validation recorded in `NEXT-SESSION.md`.**
Owner decisions at pickup: all three domains in one session; deep validation of R13 first;
`served-spec.lock.json` regenerated when compiling; no push, no PR.

- **R14-A business consumer wiring** — `strategy.claim_by_research` (registry 1339 → 1340)
  reads every strategy claim citing a research claim back through a new store query
  (`list_strategy_claims_by_research_claim_tx`) joining `strategy_claim` and `strategy_set`,
  carrying the strategy claim's approval columns and an optional `evidence_id` filter;
  `business-research` gains marketing/sales question and outcome fields and the
  `experiment_outcome` extraction schema, and enables the new built-in `market-research` pack
  (catalogue 7 → 8); walk exemption for the strategy action (API-only consumer link).
- **R14-B AHTAPol healthcare depth** — migration `0261_research_analysis_methods_2.sql` widens
  the method CHECK (expand-only) to fourteen; `ANALYSIS_METHODS` 11 → 14 with three
  deterministic in-process engines in `research.analysis_run`: `cost_effectiveness` (ICER, NMB
  at a declared WTP, CE-plane quadrant), `budget_impact` (yearly treated/cost rows, discounted
  total) and `rate_meta` (logit / Freeman-Tukey pooling with Cochran's Q and I²); `ahtapol-hta`
  enables the three engines.
- **R14-C legal research inside the gate** — `legal-research` declares its closed jurisdiction
  and authority-type vocabularies under `terminology_bindings` (data only; no canonical
  regulatory table); `research.mapping_get` (by mapping id or mapping claim id) and
  `research.mapping_for_term` (by one term side, with claim-state filter) read the existing
  R7 mapping primitive (registry 1341 → 1342); acceptance stays on the human-only
  `research.claim.accept` gate, and a mapping-kind claim carrying an interpretation state above
  `machine_proposed` is refused while the legal-governance seat is vacant.
- Derived artefacts regenerated: migration ledger 257, registry 1342 (1237 internal), data
  architecture 356 tables, walk census 89 routes / 1342 actions, web/walk surfaces.

**Acceptance.**
- `@verify=R14.1` `strategy.claim_by_research` lists the strategy claims citing a research
  claim with their approval columns, filters by evidence id and stays tenant-scoped — the
  enriched business profile enables `market-research` and validates the `experiment_outcome`
  schema — `crates/store/tests/research_consumers.rs`,
  `crates/actions/tests/strategy_capability.rs`, `crates/store/tests/research_profiles.rs`,
  `crates/store/tests/research_pack.rs`.
- `@verify=R14.2` `cost_effectiveness`, `budget_impact` and `rate_meta` run in-process
  deterministically with the expected figures and identical result/manifest hashes on re-run —
  `crates/store/tests/research_analysis.rs`,
  `crates/actions/tests/research_analysis_engines.rs`.
- `@verify=R14.3` mappings read by term side, mapping id and mapping claim id with their claim
  state and reviewer; acceptance through the human-only gate flips the state while the seat is
  vacant; a mapping-kind claim above `machine_proposed` is refused — the legal profile
  declares its jurisdiction and authority-type vocabularies — `crates/store/tests/research_legal.rs`,
  `crates/actions/tests/research_mapping.rs`.

---

## R15 — Kernel correctness, CS repo capture, AHTAPol depth, business/legal, org+toolkit seed

**Status (2026-12-23 session 3): R15-A…E implemented on `lane/research-capability`, committed
locally; static gates green; no compile, no test run, no `served-spec.lock.json` regeneration
(owner decision: static-only; the queued validation items stay in `NEXT-SESSION.md`).**

- **R15-A kernel correctness** — the renderer accepts the canonical `locale`/`headings`/`labels`
  template shape and the legacy `language` + `sections` (object map or editorial array) shape;
  the seeded profile templates declare the canonical shape (Polish headings/labels on the HTA
  templates). Content rights (`crates/store/src/research_rights.rs`): an explicit `display: false`
  refuses `research.evidence_get` / `research.source_get` and `research.output_compile` (`409
  rights_denied`), an explicit `export: false` / `display: false` / `restricted` display class
  refuses `research.output_export` (`409 rights_denied`); reads keep returning the rights
  snapshot and the restricted class stays readable on the gated read API. Analysis and output
  manifests carry the pinned context (protocol/corpus/profile versions, source retrieval
  metadata + rights, proposal models/prompt versions, supersession links, profile languages +
  template locale) via `ManifestContext` / `OutputManifestContext`. Screening auto-exclusion
  policy: a `validation_set.corpus_version_id` must name a sealed corpus version (same project),
  `monitoring.max_machine_exclusions` stops machine exclusions (`409
  screening_policy_stopping_rule_reached`) and `error_thresholds.max_false_exclusions` /
  `max_false_exclusion_rate` count machine exclusions a human later overrode (`409
  screening_policy_threshold_exceeded`).
- **R15-B CS repo evidence** — `research.repo_capture` (registry 1342 → 1343) composes
  `research.repo_snapshot` / `research.repo_read` inside the existing `docs/` allow-list and
  materialises each matched file as a hash-pinned `document` + `research_source` +
  `research_evidence` with a `<commit>:<path>` locator and rights snapshot; a path outside the
  allow-list or a protocol version of another project is `422`; `cs-research` adds the
  `repo_evidence` extraction schema.
- **R15-C AHTAPol depth** — `ahtapol-hta` enables `guideline-intelligence` and the
  `guideline_extraction` schema; `research.flow` ties the PRISMA identification counts to the
  protocol version's `research_search_run` rows (`records_identified_search|other`,
  `search_runs`, `search_hits`); per-role publication sign-off: `research.output_signoff`
  (registry 1343 → 1344) opens one human-only `research.output.signoff` approval per role the
  pinned profile declares in `publication.signoff`, bound to the exact compiled artifact hash,
  and `research.output_publish` refuses `409 research_signoff_missing` until every role signed
  (the `legal_governance` role stays behind the vacant seat — `409 position_vacant` at decide);
  bilingual review fields: `language` + `translation_status` validated (profile `languages`,
  closed status vocabulary) and recorded in `meta`, rendered into the artifact claims and CSV
  columns, and framed in the output manifest's `translation` block.
- **R15-D business and legal inside the gate** — migration `0262_research_brand_guideline.sql`:
  `strategy_brand_fact_research` (append-only brand-fact ↔ accepted research claim link,
  modelled on `strategy_claim_research`) with `strategy.brand_fact_cite_research` /
  `strategy.brand_fact_research` (registry 1344 → 1346; walk exemptions), and
  `research_guideline` (ordinary, non-canonical guideline registry; `canonicity` pinned to
  `ordinary`) with `research.guideline_register` / `research.guideline_get` (registry 1346 →
  1348). The pinned profile's `terminology_bindings` scope the legal vocabulary: claim `meta`
  jurisdiction / authority_type, mapping `method` and `confidence` range
  (`min_confidence`..`max_confidence`) and the guideline jurisdiction / authority type are
  validated against it; the denylist stays in force.
- **R15-E org and toolkit seed** — `seed/organisation.json` positions 4 → 29: a vacant seat for
  every research job (15) and for the fourteen AHTAPol research jobs; `seed_research_governance`
  seeds one department-scoped RACI `A` for each of the six research departments naming its lead
  seat (`research_lead`, `information_specialist`, `systematic_reviewer`, `methodologist`,
  `legal_analyst`, `publication_manager`); `seed/toolkits/research.json` gains `timeout_class`
  on every tool and the `repo_capture`, `guideline_register`, `output_signoff` tools (10 → 13,
  stays `draft`); `seed/tool_provenance.json` gains the three `tool:research.*` rows.
- Derived artefacts regenerated: migration ledger 258, registry 1348, data architecture 358
  tables, walk census 89 routes / 1348 actions, web/walk surfaces, ui-parity.

**Acceptance.**
- `@verify=R15.1` template shapes, rights predicates and refusals, manifest context, screening
  policy binding and threshold/stopping-rule enforcement —
  `crates/store/tests/research_output.rs`, `crates/store/tests/research_analysis.rs`,
  `crates/store/tests/research_screening.rs`, `crates/store/tests/research_compat.rs`,
  `crates/actions/tests/research_compat.rs`.
- `@verify=R15.2` `research.repo_capture` materialises the two `docs/` registers at the pinned
  commit and refuses a path outside `docs/` or a protocol version of another project —
  `crates/actions/tests/research_repo_capture.rs`.
- `@verify=R15.3` `research.flow` search-run identification counts, sign-off roles gate
  publication (legal-governance seat vacant), bilateral review fields render —
  `crates/store/tests/research_screening.rs`, `crates/store/tests/research_output.rs`,
  `crates/actions/tests/research_profile_schema.rs`.
- `@verify=R15.4` brand-fact citation link (accepted-only, append-only) and the ordinary
  guideline registry + profile-scoped mapping vocabulary —
  `crates/store/tests/research_consumers.rs`, `crates/actions/tests/strategy_capability.rs`,
  `crates/actions/tests/research_profile_schema.rs`.
- `@verify=R15.5` research seats and department RACI in the seed, AHTAPol seats, the draft
  thirteen-tool research toolkit — `crates/store/tests/research_org_template.rs`,
  `crates/actions/tests/research_tools.rs`.

---

## R16 — Full capability completion (business, AHTAPol, legal, CS, cross-cutting)

**Status (2026-12-23 session 4): R16-0, R16-A, R16-B, R16-C implemented on
`lane/research-capability`, committed locally; static gates green; Phase 0 red tests proven green
with a targeted run and clippy clean for store+actions; R16 Rust tests/compile after integration
verified by clippy only (test binaries not run — deep-validation session).**

- **R16-0 — queued red tests green** (`b314fb012c`): migration `0263` moves department name
  uniqueness to `(tenant_id, industry_id, name)` (a research template now installs over an HTA
  tenant that also has an `evidence` department; legacy industry-less rows keep a partial unique
  index); migration `0264` adds the append-only trigger on `research_dedupe_cluster` while
  `scripts/grants-runtime.sql` keeps UPDATE granted (so `resolution_resolve_tx`'s `FOR UPDATE`
  lock works) and revokes DELETE; the flow identification test commits its setup before the
  superuser seed; the legal mapping test commits setup before probe transactions; clippy lints in
  `research_output.rs`, `research.rs` and two R15 test files fixed.
- **R16-A — kernel store** (migration `0265_research_vocabularies.sql`: source-kind CHECK widened
  to the 28-kind union of all four profiles, screening decision CHECK adds `uncertain`; `0266`:
  method CHECK adds `probabilistic_analysis`, appraisal framework CHECK adds `etd` and
  `model_structure`; `0272`: `research_terminology_mapping` gains `effective_from`, `effective_to`,
  `licence_class`, `display_class` with interval/display-class checks; `0273`: `job_catalogue`
  unique per `(tenant_id, industry_id, job_key)`). `research_profile.rs` gains the pure profile
  validators (`check_source_kind`, `check_claim_kind`, `check_interpretation_state`,
  `validate_question_fields`, `validate_eligibility_fields`, `validate_outcome_fields`,
  `check_mapping_relation`, `check_mapping_vocabulary`, `check_screening_decision`,
  `check_economic_model_inputs`, `profile_rights_snapshot`); `research_rights.rs` adds
  `redistribute_allowed` and `merge_rights_snapshot`; `research_screening.rs` accepts `uncertain`
  and unions unassigned search-run sources into PRISMA identification; `research_output.rs`
  renders declared ordered template sections and adds `verify_output_tx`; `research_compat.rs`
  adds `verify_evidence_snapshot_tx`; `research_pack.rs` aligns packs and adds `pack_for_method`.
- **R16-B — actions and consumers** (`crates/actions/src/research.rs`, `strategy.rs`,
  `integrations/research_evidence.rs`, `crates/store/src/strategy_research.rs`): source-kind
  union mirrored; profile-scoped claim/interpretation/screening/mapping/question/eligibility
  validation and economic-model inputs at their actions; `probabilistic_analysis` deterministic
  engine (seeded Monte Carlo PSA) + dispatch; `etd`/`model_structure` appraisals; bilingual
  evidence languages validated against the pinned profile; guideline `authority_type` required
  when the profile declares a closed vocabulary; per-role publication sign-off enforced through
  `publication.role_authorities` (clinical → `research.output_signoff_clinical`, economic →
  `research.output_signoff_economic`, legal_governance → `research.interpretation_accept`,
  vacant-seat refusal preserved); profile rights defaults merged at capture; store/process rights
  enforced at capture and analysis input; `display: false` evidence refused (`409 rights_denied`)
  by `evidence_list` and `claim_trace`; installed-pack entitlement gating for analysis methods;
  `manifest_build`/`snapshot_verify` extended to `output_id` and `evidence_snapshot_id`
  (`snapshot_verify` returns `409 snapshot_hash_mismatch` on drift; `manifest_build` is read-only
  and reports `matches`/`verified` with `mismatches`); `repo_capture` with empty `paths` captures
  the existing `docs/`
  subtree; new reverse read `strategy.brand_fact_by_research`; mapping metadata carried through
  propose/read outputs.
- **R16-C — organisation, profiles, processes, surfaces**: software tenant gains `strategy`,
  `marketing`, `sales` departments and the 15-job/15-seat business research template installed by
  business activation; every research/AHTAPol job grant list completed for the R13–R15 actions
  (human-only gates remain request-only, `dedupe_resolve` removed from agent jobs); AHTAPol
  seeds `research.output_signoff_clinical` / `research.output_signoff_economic` authority rows
  with `publication.role_authorities`; profiles gain business `role_mappings` + `screening`,
  AHTAPol `etd`/`model_structure` appraisal schemas + `economic_model_inputs` extraction schema +
  `probabilistic_analysis` enabled method; starter protocol questions conform to their profile
  schemas; output labels add `language`/`translation_status` (pl + en); nine research process
  YAMLs allow the R13–R15 actions (94/96 covered — only human-only `dedupe_resolve` and retired
  `book_query` omitted) and updated SOPs; web console and walk gain the `/research/business`
  strategy consumer surface; walk screening renders PRISMA identification counts.
- Derived artefacts regenerated: migration ledger 264, registry 1349 actions (new
  `strategy.brand_fact_by_research`), data architecture 358 tables / 4460 columns, walk census
  90 routes / 1349 actions, walk coverage/action map/exemptions, ui-parity, web/walk surfaces.

**Acceptance.**
- `@verify=R16.1` profile validators (source/claim/interpretation/question/eligibility/outcome/
  mapping relation+vocabulary/screening decision/economic model/rights snapshot), rights helpers,
  screening `uncertain` + PRISMA union, mapping metadata, per-industry job key, output and
  evidence-snapshot verification, declared-section renderer, pack method map —
  `crates/store/tests/research_r16_kernel.rs`.
- `@verify=R16.2` action wiring of the profile vocabularies, mapping metadata, economic model +
  PSA determinism, evidence languages, guideline authority, role-authority sign-off, rights
  refusals, pack gating, manifest/snapshot verify targets, repo-capture docs default, reverse
  brand-fact read, uncertain screening — `crates/actions/tests/research_r16_actions.rs` plus the
  updated research/strategy action suites.
- `@verify=R16.3` business organisation template, grant completion, AHTAPol authority rows and
  role authorities, profile/starter conformance, process-agent coverage, business surface and
  walk flow counts — `crates/store/tests/research_r16_seed.rs`,
  `crates/store/tests/research_org_template.rs`, `crates/store/tests/research_activation.rs`,
  `apps/walk/e2e/research/research.spec.ts`, `apps/web/e2e/research.spec.ts`.

---

## R17 — Gap audit closure (business, AHTAPol, legal, CS, cross-cutting)

**Status (2026-12-23 session 5): implemented on `lane/research-capability`, committed locally;
static gates green.** Confirmed gaps from five read-only domain audits (business, AHTAPol, legal,
CS, cross-cutting) are closed; static-only validation this session, so compiles/tests and the
served-spec lock regeneration stay queued for the deep-validation session.

- **R17-A — profile ⇄ pack method entitlement** (`@verify=R17.1`,
  `crates/store/tests/research_r17_profiles.rs`): `research_pack.rs` adds
  `packs_for_method(method) -> Vec<&'static str>` (all packs whose `provides.methods` name the
  method, derived from the catalogue; `pack_for_method` kept), and `evidence-synthesis` also
  provides `experiment` so the CS profile resolves without the market-research pack. Profiles
  (R17-A): `business-research` screening decisions add `uncertain`, `enabled_methods` drops
  `meta_analysis` (only evidence-synthesis provides it, not enabled); `ahtapol-hta`
  `enabled_methods` drops `experiment`, `source_kinds` adds `journal_article` + `preprint`, and
  the 14 HTA jobs gain `role_mappings` to their seeded departments; `cs-research` `source_kinds`
  adds `journal_article`; `legal-research` `source_kinds` adds `journal_article` + `preprint`.
  Invariant test: every enabled method is provided by at least one enabled pack; every
  `role_mappings` target resolves in the seed; discovery kinds are accepted in every profile.
- **R17-B — action-side profile enforcement** (`@verify=R17.2`,
  `crates/actions/tests/research_r17_actions.rs` + updated R16 tests):
  `enforce_analysis_pack_tx` accepts a method when ANY providing pack is enabled in the pinned
  profile and installed (refusal names the providers); `research.mapping_propose` enforces the
  pinned profile's `claim_kinds` contains `mapping`; `research.protocol_version` validates a
  present `outcome` object with `validate_outcome_fields`; `research.evidence_capture` and
  `research.corpus_add` enforce the pinned profile's `source_kinds` on a linked source;
  `research.search_run` validates its discovery kinds (`journal_article`/`preprint`) against the
  pinned profile; `research.repo_capture` registers sources as `kind: "repo"` validated against
  the pinned profile, merges the pinned profile's rights defaults with caller rights and refuses
  `store: false` before writing.
- **R17-C — legal manifests pin terminology/mapping** (`@verify=R17.3`,
  `crates/store/tests/research_r17_manifests.rs`): `ManifestContext` and
  `OutputManifestContext` gain `terminology` — the project-scoped accepted mappings ordered by
  mapping id, each `{mapping_id, claim_id, from_vocabulary, from_code, to_vocabulary, to_code,
  relation, method, confidence, content_hash}` — included in the canonical manifest bodies
  (`"terminology"`), and re-checked for drift by `snapshot_verify_tx` / `verify_output_tx`.
- **R17-D — AHTAPol sign-off grants** (`@verify=R17.4`,
  `crates/store/tests/research_r17_org.rs`): `seed/organisation.json` gives the
  `research.output_signoff` request grant (`max_side_effect: write`) to the role-authority
  holders `hta_analyst`, `health_economist` and `biostatistician`; test asserts every
  `publication.role_authorities` job of the HTA profile carries the grant.
- **R17-E — business surface gate and walk grant** (`@verify=R17.5`):
  `apps/web/src/status.rs` adds `strategy.brand_fact_by_research` to the `/research/business`
  `Gate::Any`; `docs/evidence/walk-action-map.json` grants it on the business scenario; static
  gates + generated artefacts regenerated.

**Deferred to deep validation:** `served-spec.lock.json` regeneration (needs the server binary)
and `walk-grounding-check.py --actions --served served-spec.lock.json`; full compile and all
research store/action suites including the R17 test binaries.

---

## R18 — §4.6 manifest completeness and the remaining confirmed design gaps

**Status (2026-12-23 session 7): implemented on `lane/research-capability`, committed locally.**
Five read-only domain audits (business, AHTAPol, legal, CS, cross-cutting) against README
§4.2–4.7 confirmed the gaps below; each is closed in this slice.

- **R18-A — reproducibility manifest completeness (README §4.6)** (`@verify=R18.1`,
  `crates/store/tests/research_analysis.rs`, `research_r17_manifests.rs`): the analysis manifest
  gains `environment` (engine, app commit/image digest, OS/arch, BLAS, hardware class, validation
  suite, packages, convergence), `corpus` (the sealed corpus versions the inputs name),
  `translation` (`languages`, `template_locale` from the pinned profile), and evidence rights are
  recorded from `research_evidence.rights` (falling back to the source's rights) including
  document-only evidence; the output manifest gains `environment`, `executor`, `engine`
  (`name/version/seed`) and `tolerances`; `snapshot_verify_tx` reports corpus, translation and
  rights drift; formal/Lean engine runs record the engine's reported version (never a hardcoded
  "1").
- **R18-B — source handling** (`@verify=R18.2`, `research_r17_profiles.rs`,
  `crates/actions/tests/research_r18.rs`, `research_repo_capture.rs`):
  `research.source_resolve` dedupes a discovered work against every identifier it carries (not
  only the queried one); `research.source_capture` accepts an existing hash-pinned document
  (the strata_ingest/docling PDF path), persists each page/section locator as a
  `research_evidence` row (`evidence_ids`) and refuses neither/both `url` and `document_id`;
  `research.repo_capture` reports `total_matched`, `truncated` and `omitted_paths` instead of
  truncating silently; every seeded profile's `source_kinds` accepts the resolver's own kinds
  (`web_page`, `report`, `book`, `book_chapter`, `dataset`, `guideline`, `standard`).
- **R18-C — CS organisation** (`@verify=R18.3`, `research_org_template.rs`,
  `research_r17_profiles.rs`): the software industry gains the `research_engineering`
  department (ordinal 9) with the 15 research seats; the `cs` consumer activation installs it
  (not the generic research template); `cs-research` declares all 15 `role_mappings` into it.
- **R18-D — legal/exports/compat alignment** (`@verify=R18.4`,
  `crates/store/tests/research_compat.rs`, `crates/actions/tests/research_r18.rs`):
  `research_synthesis` SOP routes mappings through `research.mapping_propose` (never
  `claim_propose`); `research.output_export_list` + `export_list_tx` close the compat `exports`
  list read; `SCIENTIFIC-COMPAT` `screening` row aligned with the implemented predicate (holding
  the seat does not unblind another member's decision); `exports` row names the list action.
- **R18-E — surfaces** (`@verify=R18.5`): `apps/web/e2e/research.spec.ts` visits
  `/research/corpus` and `/research/screening` literally so the web-coverage gate sees them;
  walk action map grants `research.output_export_list`; census/screens/registry/dump
  regenerated at 1350 actions; `served-spec.lock.json` regenerated.

**Validation:** static gates green at R18 HEAD; compile (`cargo-guard check` store+actions
`--all-targets`), clippy, the research store/action suites and the served-spec lock regeneration
are run in the Phase 0 + R18 close-out of this session; `gate-affected.sh` remains queued because
another session holds the shared gate lock.

---

## R19 — Session-8 fresh audit closure (adversarial defects + conformance truth)

**Status (2026-12-24 session 8): implemented on `lane/research-capability`, committed locally.**

**User story:** As a research sponsor and quality reviewer, I want every research primitive to
enforce the contract it declares — lifecycle, rights, screening and manifest truth — so that
accepted evidence, blinded decisions and published outputs cannot be altered around the human
gates, and the design documents describe exactly what the kernel implements.

```gherkin
Feature: Research kernel enforces its declared contracts

  Scenario: A malformed publication policy cannot fail open
    Given a research profile whose publication block is present but malformed
    When a version is created or an output publication state is checked
    Then the kernel refuses it instead of treating it as no dual control and no sign-off

  Scenario: A rights snapshot that forbids storage cannot store
    Given a research source, capture or import record whose rights set store false
    When the caller tries to store it
    Then the call is refused with rights_denied (quarantined for an import record) @verify=R19.1

  Scenario: Lifecycle and settlement stamps cannot be rewritten out of band
    Given a protocol draft, a profile draft, or a settled observation or claim
    When the runtime role directly updates a lifecycle status or a settlement stamp
    Then the database refuses illegal transitions and frozen stamps @verify=R19.2

  Scenario: Screening decisions stay blinded and in vocabulary
    Given an unblinded conflict and a caller who does not hold its adjudicator seat
    When the caller repeats the unblind request, or adjudicates with a reason outside the protocol vocabulary
    Then the call is refused instead of returning the blinded view or recording an out-of-vocabulary reason @verify=R19.3

  Scenario: Sources and captures report omits and malformed years honestly
    Given a discovery work with an out-of-range year, a repo capture whose file read fails, or a capture with an empty locator
    When the caller invokes source resolution, repo capture or source capture
    Then the malformed year is ignored, the omitted path is reported, and the empty locator is refused before any capture side effect @verify=R19.4
```

### R19-A — kernel hardening (adversarial audit, confirmed defects)

- **R19-A1 profile policy fail-closed** (`@verify=R19.1`, `research_profile.rs`,
  `research_output.rs`, `crates/actions/src/research.rs`): `validate_profile_definition` at
  `profile_version_create_tx` rejects a malformed `publication` block (`publication` not an
  object; `dual_control` not bool; `signoff` not an array of non-empty strings;
  `role_authorities` not an object of non-empty strings). `publish_check_tx` and the sign-off
  gate effect in `apply_research_gate_effect_tx` return `Invalid`/`422 invalid_value` instead
  of defaulting open.
- **R19-A2 storage-rights enforcement** (`@verify=R19.1`, `crates/actions/src/research.rs`,
  `research_compat.rs`, migration 0276): `research.source_resolve` and
  `research.source_capture` refuse `store: false` rights with `409 rights_denied`;
  `research.import_create` quarantines such a record with the new closed-set reason
  `rights_denied`.
- **R19-A3 lifecycle and settlement guards** (`@verify=R19.2`, migration 0276):
  `research_protocol_version` accepts only `draft -> locked` (with a real approved
  `research.protocol.lock` approval) and `locked/superseded -> superseded` with lock stamps
  frozen; `research_profile_version` accepts only `draft -> active` with activation stamps and
  `active -> superseded` with stamps frozen; `refuse_research_observation_rewrite` and
  `refuse_research_claim_rewrite` freeze every settlement stamp (`accepted_*`, `rejected_*`,
  `superseded_*`) after settlement so a legal transition changes only its own stamp group.
- **R19-A4 screening guards** (`@verify=R19.3`, `research_screening.rs`): the idempotent
  `conflict_unblind_tx` branch requires the actor to be the unblinding member and still hold the
  adjudicator seat (`seat_not_held` otherwise); `conflict_adjudicate_tx` enforces the protocol's
  `screening.exclusion_reasons` vocabulary through the shared helper used by
  `decision_decide_tx`.
- **R19-A5 source/capture honesty** (`@verify=R19.4`, `crates/actions/src/research.rs`):
  `read_discovery_work` range-checks the year as `i64` before casting (numeric and string
  branches); `research.repo_capture` records every skipped matched path (failed read, non-`found`
  status, invalid hash) in `omitted_paths` and sets `truncated` when any eligible file is
  omitted; `research.source_capture` refuses an empty locator (`{}`) with `422 invalid_value`
  before invoking `research.web_capture`.

Tests: `crates/store/tests/research_r19.rs`, `crates/actions/tests/research_r19.rs`; fixture
updates in `crates/store/tests/{research_output,research_profiles,research_screening}.rs`.

### R19-B — conformance truth and seed grants

- **R19-B1 documentation truth** (`@verify=R19.1`, `README.md`, `PLAN.md`,
  `SCIENTIFIC-COMPAT.md`): corrected claims now match the implementation — `analysis_run`
  composes in-process `conveyor_scientific::stats` (engine `conveyor-scientific`) and the
  `scientific_formal.*` / `lean4.*` actions, no sandbox; `screen_score` records a caller-supplied
  proposal; `source_capture` uses `research.web_capture` or an existing hash-pinned document
  (no direct strata_ingest/docling invoke); `dedupe_cluster` records caller-supplied candidate
  clusters; §4.6 names the manifest fields actually recorded and lists what is not; vocabularies
  include `uncertain`/`rejected`/`unavailable`; engine names, migration numbers (0272/0273),
  R1–R18, activation templates and process-file list corrected.
- **R19-B2 seeded read grant** (`@verify=R19.1`, `seed/organisation.json`,
  `seed/processes/types/research_publication.yaml`): the four seeded role grant lists and the
  publication process gain `research.output_export_list` (`max_side_effect: read`).
- **R19-B3 generated catalogue** (`@verify=R19.2`): `data-entities.json` regenerated for the
  widened quarantine-reason CHECK (migration 0276).

### Source-delta register (AHTAPol / archived repos — unincorporated ideas, not in this lane)

Session-8 source re-read confirmed these ideas exist in `nonagenticai/AHTAPol` and archived
research repos beyond README §2 and PLAN R1–R19. They are **not** implemented here; each is a
candidate extension for an owner decision, with source evidence:

| # | Idea | Source | Size |
|---|---|---|---|
| S1 | Rights as (action × use_basis) incl. `provider_send`/`model_inference`, translation, territory, attribution, expiry, link-only zone | AHTAPol `16` L440-470; guideline-KB scope L510-548 | M |
| S2 | Screening blinding aggregates: own-assignments-only queue, no aggregate while blinded, 404 not 403 | `evidence_review_service` README L47-50 | S/M |
| S3 | Analysis `use_mode` exploratory/publication, `unreviewed|accepted|rejected` diagnostic decision, publication gating | AHTAPol `10` L556-562 | M |
| S4 | Output withdraw/supersede and producer flow counts/`canonical_counts_hash` in compiled output | AHTAPol `12` L88, `16` L2286-2290; `research_output_service` README L14-18 | S/M |
| S5 | EvidenceLocation typed selector union, selector schema, quoted-text digest, locator resolve round-trip | AHTAPol `10` L191-226; `research_contracts` locator selector schema | M |
| S6 | Evidence-snapshot gates ledger (`gates_evaluated`/`fully_gated`) with protocol/corpus pins | `evidence_review_service` README L165-172 | S/M |
| S7 | `ResearchObject` study grouping: one primary report, included-only, citation precondition | `evidence_review_service` README L75-84 | M |
| S8 | Evidence-synthesis depth: raw arms, measures, REML/HK, prediction intervals, subgroup/meta-regression, Egger/PET-PEESE, zero-cell | AHTAPol `10` L563-591 | M/L |
| S9 | Terminology release pinning, `ConceptRef(system, release, code)`, release diff/migration | AHTAPol `09` L1126-1177, `16` L1033-1077 | M |
| S10 | Survival fit/partitioned survival and EVPI/CEAC/CEAF for economic models | AHTAPol `09` L666-696, `10` L594-606 | M/L |
| S11 | Country/field source packs, authority-verification levels, surveillance change detection (never auto-withdraw on 404) | guideline-KB scope L274-320; AHTAPol `16` L706-764 | L |
| S12 | Inter-rater reliability (κ/ICC/Fleiss) for blinded screening and appraisal | AHTAPol `00-REVIEW` L76 | S |
| S13 | Field-level provenance (`FieldProvenance` JSON-pointer refs) and typed absence/completeness claims | AHTAPol `16` L405-423 | S/M |
| S14 | Bitemporal assertions (`valid_at`/`known_at`, half-open intervals, retroactive correction) | AHTAPol `16` L310-345 | L |
| S15 | Rich `ProposalBundle` (classification, calibrated confidence, alternatives, validation issues) | AHTAPol `10` L226-242 | S/M |

Also noted: contradiction reporting / Chain-of-Verification (`scientific-processor`
`contradiction_service.py`, `cove_service.py`), and the released canonical-hash profile
(`research_contracts`). Conformance finding: extraction acceptance and appraisal judgement
project gates (`extraction_accepted`, `appraisal_judged`) are catalogue/phase metadata with no
acceptance action yet — candidate for owner prioritisation alongside S3.

### R19 file-ownership map

- Store + migration: `crates/store/src/{research_profile,research_output,research_screening,research_compat,migrate}.rs`,
  `migrations/0276_research_r19_guards.sql`, store tests `research_r19.rs` + fixture updates.
- Actions: `crates/actions/src/research.rs`, `crates/actions/tests/research_r19.rs`.
- Docs: `docs/plans/research-capability/{README,PLAN,SCIENTIFIC-COMPAT}.md`.
- Seed: `seed/organisation.json`, `seed/processes/types/research_publication.yaml`.
- Generated: `docs/design/architecture/data-entities.json`.

**Validation:** see `NEXT-SESSION.md` session-8 handoff for the recorded gate results.

---

## R20 — Source-delta register implementation (session 9: all S1–S15 + conformance leftovers)

**Status (2026-12-25 session 12): R20 CLOSED and DEEP-VALIDATED on `lane/research-capability`, local commits only.** Session 12: audit-2..13 test backfill, compile/clippy clean, all research Postgres suites green, served-spec lock 1458 ops (1392 actions), GEMBA-WALK/T2/T4/T16/T14 receipts re-recorded, design-pack data green (pin 17b17c4c, 2,220 outputs), origin/main merged six times through 6d50b11f17; main's 0272-0279 migrations kept and the lane's own migrations renumbered to 0280-0298 (next free 0299). Full `gate-affected.sh` green at e42301e8a9 except the end-of-run check 1a because origin/main advanced to b9b96f9849 during the run; merge it and re-run before the PR. The single PR remains owner-gated. **Session 11 status:** Implemented session 9: R20-B, R20-E, R20-F, R20-L, R20-0 conformance, R20-AUDIT and R20-AUDIT-2 (all 17 fresh-audit findings). Implemented session 10: R20-A (`@verify=R20.1`, migration 0279), R20-C (`@verify=R20.3`, migration 0280), R20-D (`@verify=R20.4`, migration 0281), R20-P (`@verify=R20.16`, migration 0282), R20-Q (`@verify=R20.17`, migration 0283), R20-R (`@verify=R20.18`, no migration — profile module + actions). Implemented session 11: R20-I (`@verify=R20.9`, migration 0284), R20-O (`@verify=R20.15`, migration 0285), R20-M (`@verify=R20.13`, migration 0286), R20-N (`@verify=R20.14`, migration 0287), R20-G (`@verify=R20.7`, migration 0288), R20-K (`@verify=R20.11`, migration 0289), R20-H (`@verify=R20.8`, migration 0290), R20-J (`@verify=R20.10`, migration 0290). All 18 R20 slices implemented; deep validation queued. Also this session: `output_withdraw`/`output_supersede`/`analysis_decide`/`rights_*`/`contradictions`/`verification_run` walk grants; test writing for the session-9 audit fixes is still queued for the deep-validation session. Static gates green; compile/tests/clippy not run (see NEXT-SESSION.md session-10 handoff).

**User story:** As a research sponsor, quality reviewer and legal/health-economics researcher, I
want the ideas recorded in the session-8 source-delta register implemented as first-class
conveyor primitives — per-action rights, blinded screening aggregates and reliability measures,
study grouping, gates ledger, analysis depth, output control, typed evidence selectors,
terminology releases, provenance, bitemporal assertions, source packs and surveillance — so
that every research workflow the AHTAPol and archived-repo designs anticipate runs on the same
evidence spine, gates and reproducibility manifest.

```gherkin
Feature: The research kernel carries the full source-delta register

  Scenario: Rights are evaluated per action and use basis
    Given a rights grant that allows storage and display but forbids provider_send or model_inference for a licensed source
    When capture, analysis input, export, display and provider-bound use each evaluate the grant
    Then each use is allowed or refused on its own basis with territory, attribution, expiry and link-only honoured @verify=R20.1

  Scenario: Blinded screening never leaks aggregate information
    Given a blinded screening round with two reviewers
    When a reviewer asks for their queue, the stage counts or a hidden row
    Then the queue lists only the reviewer's own assignments, no aggregate is returned while blinded, and a hidden row is not found rather than forbidden @verify=R20.2

  Scenario: An exploratory analysis run cannot be published without a decision
    Given an analysis run recorded with use_mode exploratory or a diagnostic decision left unreviewed
    When an output tries to compile or publish that run
    Then it is refused until the run is accepted for publication, and a rejected diagnostic decision stays refused @verify=R20.3

  Scenario: Withdrawn or superseded outputs and canonical counts stay honest
    Given a published output with producer flow counts
    When it is withdrawn or superseded, or its compiled artifact is verified
    Then the state moves only through the human action, the successor links back, and canonical_counts_hash detects any count drift @verify=R20.4

  Scenario: Evidence locations carry a typed selector and quoted-text digest
    Given a page, paragraph, section, quote or offset selector with quoted text
    When the evidence is captured and later resolved
    Then the selector union is validated, the quoted-text digest is pinned, and the resolve round-trip reproduces the same location @verify=R20.5

  Scenario: Evidence snapshots record the gates they evaluated
    Given an evidence snapshot built over a protocol version and corpus version
    When the snapshot manifest is read
    Then gates_evaluated, fully_gated and the protocol/corpus pins are recorded and verify against the rows @verify=R20.6

  Scenario: Included evidence is grouped into one study object
    Given an included primary report and its companion documents
    When a research object is created and members are added
    Then exactly one primary report is allowed, only included sources join, and acceptance requires the citation precondition @verify=R20.7

  Scenario: Evidence synthesis supports the AHTAPol depth methods
    Given a meta-analysis spec naming raw arms, a measure and REML/HK, prediction interval, subgroup, Egger or PET-PEESE parameters
    When the analysis runs with a zero cell
    Then the corrected method is executed deterministically and the result records the estimator, interval and diagnostics @verify=R20.8

  Scenario: Terminology mappings pin a released concept reference
    Given a terminology mapping between systems
    When it is proposed, accepted and later compared across releases
    Then each side pins ConceptRef(system, release, code), and a release diff reports added, removed and re-keyed codes @verify=R20.9

  Scenario: Survival and economic models run deterministically
    Given a partitioned-survival or cost-effectiveness spec with transition inputs and uncertainty draws
    When the analysis runs
    Then survival_fit, partitioned_survival, evpi, ceac or ceaf returns its result and the manifest pins the method and parameters @verify=R20.10

  Scenario: Country and field source packs verify authority and detect change
    Given a country or field source pack with authority-verification levels
    When its sources are registered and a surveillance check runs against a moved or missing source
    Then the authority level is recorded and change is reported without ever auto-withdrawing on a 404 @verify=R20.11

  Scenario: Inter-rater reliability is computed over blinded decisions
    Given blinded screening or appraisal judgements from two or more reviewers
    When reliability is computed
    Then Cohen's kappa, Fleiss' kappa, ICC and agreement rates are returned without de-blinding reviewer identity @verify=R20.12

  Scenario: Field-level provenance and typed absence are recorded
    Given an observation or claim over an extracted document with JSON-pointer fields
    When field provenance is set
    Then each pointer resolves to its evidence or observation, and typed absence or completeness claims record what was not found @verify=R20.13

  Scenario: Assertions are bitemporal and corrections retroactive
    Given an assertion with valid_at and known_at half-open intervals
    When it is read as of an earlier known time and later corrected retroactively
    Then the earlier view is unchanged, the correction supersedes through the gate, and no frozen row is rewritten @verify=R20.14

  Scenario: Proposals carry a rich bundle
    Given an extraction or appraisal proposal
    When it is proposed with classification, calibrated confidence, alternatives and validation issues
    Then the bundle is validated against the profile schema and recorded with the proposal @verify=R20.15

  Scenario: Extraction and appraisal acceptance run through project gates
    Given a project whose extraction or appraisal phase gate requires acceptance
    When a caller accepts or rejects extraction or appraisal output
    Then a human-only approval gate governs the transition and the seated authority is enforced @verify=R20.16

  Scenario: Contradictions and Chain-of-Verification are reported
    Given a set of accepted claims and their evidence links
    When contradiction reporting or verification runs
    Then conflicting claim pairs are reported with their evidence, and a verification pass records its questions, answers and locators @verify=R20.17

  Scenario: Canonical hashes are pinned to a released hash profile
    Given the released canonical-hash profile
    When manifests, outputs and exports are hashed or verified
    Then the profile id and version are pinned and its conformance fixtures pass @verify=R20.18
```

### R20-A — rights as (action × use_basis) (S1, `@verify=R20.1`)

**Implemented (session 10, migration `0279_research_rights_grant.sql`).**

- `crates/store/src/research_rights.rs`: `USE_BASES` (`store`, `display`, `export`,
  `analysis_input`, `redistribute`, `provider_send`, `model_inference`, `translation`) and
  `evaluate_use(rights, action, use_basis, &UseCheck { territory, attribution, at })` — an
  explicit per-basis flag (`use_bases.<basis>` or top-level key) falls back to the legacy flags;
  `territories`/`territory` (with `*`/`world`), `expires_at`/`valid_until`, `attribution_required`
  (or `attribution: "required"`) on the six publishing/sending bases, and `link_only`/`zone:
  "link_only"` (only `display` allowed) are honoured, each with a machine reason (`denied`,
  `expired`, `territory`, `attribution_required`, `link_only`, `unknown_use_basis`). The existing
  predicates (`store_allowed`, `display_allowed`, `export_allowed`, `analysis_input_allowed`,
  `redistribute_allowed`, `merge_rights_snapshot`) are preserved and delegate to it; new
  `provider_send_allowed`, `model_inference_allowed`, `translation_allowed`.
- `research_rights_grant` (append-only trigger, forced RLS, `scripts/grants-runtime.sql`): the
  per-subject override layer — tenant/source/evidence subject, action or `*`, use basis, allowed,
  territory, attribution, expires_at, link_only. `grant_set_tx` validates vocabularies and that
  the subject exists (`NotFound` 404); `grant_list_tx`; `apply_grants` folds the winning grants
  (subject exact action > subject wildcard > tenant exact action > tenant wildcard, latest row
  first) into an effective snapshot; `evaluate_subject_use_tx` is the database-backed evaluator.
- Actions `research.rights_set` (write), `research.rights_get`, `research.rights_check` (read);
  enforcement sites `ensure_analysis_input_rights_tx` (`analysis_input`),
  `ensure_draft_evidence_rights_tx` and `ensure_document_source_rights_tx` (`model_inference`,
  `analysis_input`, `display`) and the evidence-capture source store check evaluate their basis
  through `evaluate_subject_use_tx`; display/export/capture predicates delegate to the evaluator.
- Walk catalog: the three actions are named on the `/research/evidence` screen
  (`screens.json`, `research_catalog.rs`, walk-action-map grant); census re-frozen (1,374
  actions); `data-entities.json` catalogue + glossary entries; claims/residuals.
- Tests: `crates/store/tests/research_rights.rs` (evaluator rules, grant priority/validation,
  append-only), `crates/actions/tests/research_rights.rs` (check/set/get round trip).

### R20-B — screening blinding aggregates (S2, `@verify=R20.2`)

- `crates/store/src/research_compat.rs`: `screening_queue_tx` while `!completed` is
  own-assignments-only (assignments of seats the viewer holds plus assignments the viewer
  decided), returns no aggregate stage counts (`stages` empty, `blinded: true`) and returns
  `NotFound` (404) for a `position_id` the viewer does not hold; after completion the full
  assignment list and counts return. `screen_stages_tx` withholds per-stage counts as zero with
  `blinded: true` while incomplete. `ScreenQueueOut` / `ScreenStagesOut` carry `blinded`.
- Tests: `crates/store/tests/research_compat.rs` (queue/stages tests updated for own-only,
  withheld counts, foreign-seat 404, anonymous viewer empty) and
  `crates/actions/tests/research_compat.rs` (`blinded: true`).

### R20-C — analysis use_mode and diagnostic decision (S3, `@verify=R20.3`)

**Implemented (session 10, migration `0280_research_diagnostic_decision.sql`).**

- `crates/store/src/research_analysis.rs`: `ANALYSIS_USE_MODES` (`exploratory | publication`) and
  `use_mode` on `research_analysis_spec` and `research_analysis_run` (copied from the spec;
  defaults `exploratory`; part of the spec canonical hash); `DIAGNOSTIC_DECISIONS`
  (`unreviewed | accepted | rejected`) and the append-only `research_diagnostic_decision` table
  (latest row per run wins, absence = `unreviewed`, a `rejected` decision is terminal for its
  run); `diagnostic_decision_record_tx` (advisory-lock serialised), `_current_tx`, `_list_tx`
  and `run_publishability_tx`; action `research.analysis_decide` (write; human-only
  `403 diagnostic_requires_human`). `research.analysis_spec` accepts `use_mode`, the spec and
  run outputs carry it.
- `crates/store/src/research_output.rs`: `compile_check_tx` and `publish_check_tx` refuse a
  snapshot whose analysis run is exploratory, unreviewed or rejected.
- Walk catalog: `research.analysis_decide` on `/research/analysis` (`screens.json`,
  `research_catalog.rs`, walk-action-map grant); census re-frozen (1,375 actions);
  `data-entities.json` catalogue + glossary for the new table and `use_mode` columns.
- Tests: `crates/store/tests/research_analysis.rs`
  (`an_exploratory_or_unreviewed_run_cannot_be_published_and_rejection_is_terminal`) and
  `crates/actions/tests/research_r20.rs`
  (`the_analysis_decide_action_validates_its_vocabulary_and_run`); the output/kernel test
  fixtures now seed publication runs with an accepted decision.

### R20-D — output withdraw/supersede and canonical counts (S4, `@verify=R20.4`)

**Implemented (session 10, migration `0281_research_output_withdraw.sql`).**

- `crates/store/src/research_output.rs`: states `withdrawn | superseded` with `supersedes_id`
  (write-once successor link), `withdrawn_by`, `withdrawn_at`, `withdraw_reason`;
  `output_withdraw_tx` (`published -> withdrawn`) and `output_supersede_tx`
  (`published -> superseded`, successor links back; different project/snapshot/state checks);
  `canonical_counts` / `canonical_counts_hash` (pinned claims/observations/analysis_runs)
  recorded in the compiled artifact and manifest and verified by `verify_output_tx` against
  the snapshot, the JSON artifact and the manifest; `publish_check_tx` refuses a
  withdrawn/superseded output with the new `Withdrawn(state)` error (`409 output_withdrawn`).
- Migration widens the status CHECK, adds the columns/FKs/CHECKs and replaces
  `guard_research_output()` so `published -> withdrawn | superseded` is the only new edge, the
  publication identity is frozen and `supersedes_id` is write-once before publication.
- Actions `research.output_withdraw`, `research.output_supersede` (human-only
  `403 output_withdrawal_requires_human`); the output view carries the four fields; walk
  catalog `/research/outputs` names both; census re-frozen (1,377 actions); catalogue/glossary.
- Tests: `crates/store/tests/research_output.rs`
  (`a_published_output_is_withdrawn_or_superseded_and_counts_drift_is_detected`) and
  `crates/actions/tests/research_r20.rs`
  (`the_output_withdraw_and_supersede_actions_validate_their_targets`).

### R20-E — typed EvidenceLocation selector union (S5, `@verify=R20.5`)

- `crates/store/src/research_evidence.rs`: `EVIDENCE_SELECTOR_KINDS` (page, char_range,
  section, paragraph, quote, figure, table, xpath, time, doi), `validate_selector` (typed kind
  fields; legacy kind-less selectors stay accepted), `quoted_text_digest` (SHA-256 hex of the
  trimmed quoted text), `sealed_selector` (pins `quoted_text_digest` at capture; an explicit
  digest must match), `evidence_capture_tx` validates and seals the selector, and
  `evidence_locator_resolve_tx` re-validates the selector, checks the digest and recomputes the
  target hash (round-trip).
- Action `research.locator_resolve` (`research:read`; 404 unknown evidence, `rights_denied`
  on a `display: false` snapshot); walk `/research/evidence` action entry and grant; census
  re-frozen (1371 actions).
- Tests: `crates/store/tests/research_evidence.rs` (typed capture, digest pin, matching and
  mismatched digests, unknown kind, reversed char_range, every kind validates, legacy selector
  accepted, round-trip `resolves: true`) and `crates/actions/tests/research_r20.rs` (action
  round-trip and 404).

### R20-F — evidence-snapshot gates ledger (S6, `@verify=R20.6`)

- `crates/store/src/research_compat.rs` `evidence_snapshot_manifest_tx`: the manifest now
  records `protocol` (`version_id`, `version_no`, `content_hash`, `status`), `corpus` (the
  latest sealed corpus version of the protocol's project, or null), `gates_evaluated`
  (`screening_complete`, `protocol_pinned`, `evidence_present`), the `gates` status map and
  `fully_gated` (screening complete and protocol pinned and evidence present); the snapshot's
  content hash pins the whole ledger.
- Tests: assertions added in `crates/store/tests/research_compat.rs`
  (`an_evidence_snapshot_pins_the_accepted_spine_and_is_append_only_and_tenant_isolated`).

### R20-G — ResearchObject study grouping (S7, `@verify=R20.7`)

**Implemented (session 11, migration `0288_research_object.sql`).**

- `crates/store/src/research_object.rs`: `research_object` and `research_object_member`
  (append-only, tenant RLS, runtime grants revoked UPDATE/DELETE): one primary report per
  object (`research_object_member_one_primary_idx`), included-only role vocabulary
  (`primary | included`), exactly one of document/source/evidence target per member, and the
  citation precondition (a member joins only when at least one `research_evidence` row cites
  it — store check and `research_object_member_citation` trigger).
  `object_create_tx`, `object_add_member_tx`, `object_get_tx` (members primary first),
  `object_list_tx`.
- Actions `research.object_create`, `research.object_add`, `research.object_get`,
  `research.object_list`; walk catalog `/research/evidence` names all four; census re-frozen
  (1,390 actions). Toolkit seed entries are not extended (the R20-Q/R/M/N actions likewise carry
  no toolkit tool row).
- Tests: `crates/store/tests/research_object.rs` and
  `crates/actions/tests/research_object.rs`.

### R20-H — evidence-synthesis depth (S8, `@verify=R20.8`)

**Implemented (session 11, migration `0290_research_synthesis_survival_methods.sql`).**

- `apps/scientific/src/stats.rs`: `reml_tau2` (REML iterative estimator), `hartung_knapp`
  (HK–Sidik–Jonkman interval with `t_{k-1}`), `prediction_interval` (`t_{k-2}` over
  `tau^2 + se^2`), `egger_test` (weighted regression of `y/se` on precision), `pet_peese`
  (PET slope on `se`, PEESE intercept on variance), `raw_arm_effect` for `or | rr | rd` with
  0.5 continuity correction on a zero cell (reported as `continuity_corrected`), and
  `meta_regression` (WLS with covariates, residual Q, coefficient standard errors).
- Method vocabulary +2: `meta_regression`, `raw_arm_meta`; `meta_analysis` gains an optional
  `estimator` (`dl | reml | hk`) and reports `tau2_reml` and `prediction_interval`; both new
  methods are provided by the `evidence-synthesis` pack and are numeric-tolerance methods.
- Tests: `crates/actions/tests/research_analysis_engines.rs`
  (`meta_regression_and_hk_pooling_are_deterministic`,
  `raw_arm_meta_handles_zero_cells`).

### R20-I — terminology release pinning (S9, `@verify=R20.9`)

**Implemented (session 11, migration `0284_research_terminology_release_pin.sql`).**

- `crates/store/src/research_terminology_mapping.rs`: optional release pin on both mapping
  sides — `from_system`/`from_release`, `to_system`/`to_release` (`ConceptRef(system, release,
  code)` alongside the existing vocabulary/code); a complete non-empty pair is required on the
  side pinned (store validation and migration CHECKs); the manifest entry carries the pin
  fields (and their hash contribution) only when set, so legacy mappings keep their hash.
  `mapping_diff_tx` compares the accepted mappings pinned to two releases of one system, keyed
  on `(from_code, to_vocabulary, to_code)`, returning added, removed, changed (relation,
  confidence or `to` release differ) and unchanged.
- Actions `research.mapping_diff` (read); `research.mapping_propose` input and every
  `MappingOut` carry the pin fields; walk catalog `/research/evidence` names the action; census
  re-frozen (1,384 actions).
- Tests: `crates/store/tests/research_protocol.rs`
  (`mapping_release_diff_reports_added_removed_and_changed`) and
  `crates/actions/tests/research_mapping.rs`
  (`mapping_release_pin_round_trips_and_diffs_releases`).

### R20-J — survival and economic models (S10, `@verify=R20.10`)

**Implemented (session 11, migration `0290_research_synthesis_survival_methods.sql`).**

- `apps/scientific/src/stats.rs`: `survival_fit` (Kaplan–Meier curve, median survival, RMST
  to a horizon), `partitioned_survival` (per-cycle survival proportions, costs, utilities,
  discounting, ICER), `evpi` (`E[max NMB] - max E[NMB]` over sampled runs), `ceac` (probability
  each strategy is cost-effective per threshold), `ceaf` (frontier: highest expected NMB and
  its probability per threshold); samples carry a `run` id pairing the draws.
- Method vocabulary +5: `survival_fit`, `partitioned_survival`, `evpi`, `ceac`, `ceaf`; all
  are added to `ECONOMIC_MODEL_METHODS` (profile `economic_model` inputs required) and to the
  `health-economics` pack.
- Tests: `crates/actions/tests/research_analysis_engines.rs`
  (`survival_and_economic_models_are_deterministic`).

### R20-K — country/field source packs and surveillance (S11, `@verify=R20.11`)

**Implemented (session 11, migration `0289_research_source_surveillance.sql`).**

- `research_source.authority_level` (`unverified | declared | verified | primary`, default
  `unverified`) accepted by `research.source_register` and returned by every source read.
- `research_pack.rs`: two new built-in packs — `country-packs` (country-scoped official source
  packs with authority levels) and `field-packs` (healthcare, legal, business and
  computer-science source packs); catalogue is now 10 packs.
- `crates/store/src/research_source.rs`: append-only `research_surveillance_check` table with
  `surveillance_check_record_tx` / `_list_tx` — records the outcome
  (`unchanged | changed | gone | unreachable`), HTTP status, validators, content hash and the
  previous hash, derives `change_detected`; a `gone` (404) or `unreachable` outcome is reported
  and never auto-withdraws the source (no mutation of `research_source` or evidence).
- Action `research.surveillance_check` (write); walk catalog `/research/evidence` names it;
  census re-frozen (1,391 actions).
- Tests: `crates/store/tests/research_pack.rs`
  (`country_and_field_packs_are_in_the_built_in_catalogue`),
  `crates/store/tests/research_surveillance.rs`
  (`surveillance_check_reports_change_and_never_auto_withdraws`) and
  `crates/actions/tests/research_r20.rs`
  (`surveillance_check_action_reports_change_without_withdrawing`).

### R20-L — inter-rater reliability (S12, `@verify=R20.12`)

- New `crates/store/src/research_reliability.rs`: `agreement_rate`, `cohen_kappa` (pairwise,
  mean over defined pairs), `fleiss_kappa` (generalized varying-m), `icc_1_1` (one-way random
  effects over the ordinal coding), `compute_summary`, and `reliability_compute_tx` over the
  current leaf screening decisions (kind `screening`, refused `Blinded` while the screening is
  not complete) or appraisal draft judgements (kind `appraisal`). The report carries counts and
  coefficients only — never a rater identity.
- Action `research.reliability_compute` (`research:read`; 409 `screening_blinded`, 422
  `invalid_value`, 404 unknown protocol version); walk read in `screens.json`
  `/research/screening`, destination table, e2e mock, walk action-map grant.
- Tests: `crates/store/tests/research_compat.rs` (blinded refusal, completed screening
  coefficients 0.75/0.5/0.4667/0.5714, appraisal coefficients, no identity), unit tests in
  `research_reliability.rs`, `crates/actions/tests/research_r20.rs`.

### R20-M — field-level provenance and typed absence (S13, `@verify=R20.13`)

**Implemented (session 11, migration `0286_research_field_provenance.sql`).**

- Append-only table `research_field_provenance` (tenant RLS, runtime grants revoked UPDATE/
  DELETE, immutability trigger): an RFC 6901 JSON pointer (`field_path`), `presence`
  (`present | absent`), a typed `absence_reason` (`not_reported | not_applicable | withheld |
  unavailable | not_searched`, required iff absent, refused on a present field),
  `completeness` (`complete | partial | unknown`), the supporting `evidence_id` and `locator`,
  target `(target_kind, target_id)` over observation, claim or evidence.
- `crates/store/src/research_evidence.rs`: `field_provenance_set_tx` / `_get_tx` / `_list_tx`
  with JSON-pointer, absence and completeness validation.
- Actions `research.provenance_set` (write) and `research.provenance_get` (read by id or by
  target); walk catalog `/research/evidence` names both; census re-frozen (1,386 actions).
- Tests: `crates/store/tests/research_evidence.rs`
  (`field_provenance_records_typed_absence_and_refuses_malformed_input`) and
  `crates/actions/tests/research_r20.rs` (`provenance_actions_record_and_read_typed_absence`).

### R20-N — bitemporal assertions (S14, `@verify=R20.14`)

**Implemented (session 11, migration `0287_research_bitemporal.sql`).**

- `crates/store/src/research_bitemporal.rs`: `BitemporalInterval` (`valid_from`, `valid_to`,
  `known_from`, `known_to`) with `resolve` (defaults both starts to now; refuses a reversed
  half-open window), `contains_instant` and `parse_optional_instant`.
- `research_claim`, `research_observation`, `research_guideline`: four interval columns with
  half-open CHECKs (`valid_to > valid_from`, `known_to > known_from`) beside the untouched
  settlement stamps; `claim_list_as_of_tx`, `observation_list_as_of_tx`,
  `guideline_list_as_of_tx` filter on `as_of` (knowledge window) and `valid_at` (valid window),
  both half-open (`from <= t < to`); a retroactive correction is a superseding row with a past
  `valid_from` and its own `known_from`.
- `research.observation_propose`, `research.claim_propose`, `research.guideline_register`
  accept the four optional RFC3339 interval inputs; outputs carry `valid_from`/`valid_to`/
  `known_from`/`known_to`; `research.observation_list`, `research.claim_list` and
  `research.guideline_get` accept `as_of` / `valid_at`.
- Tests: `crates/store/tests/research_evidence.rs`
  (`bitemporal_intervals_round_trip_and_as_of_views_are_half_open`) and
  `crates/actions/tests/research_r20.rs`
  (`bitemporal_actions_round_trip_and_filter_by_as_of`).

### R20-O — rich ProposalBundle (S15, `@verify=R20.15`)

**Implemented (session 11, migration `0285_research_proposal_bundle.sql`).**

- `crates/store/src/research_tooling.rs`: `ProposalBundle` (classification, calibrated
  confidence, alternatives, validation issues) carried on `NewExtractionProposal` and
  `NewAppraisalDraft` and stored on both proposal rows (`classification`,
  `calibrated_confidence`, `alternatives`, `validation_issues`); `validate_proposal_bundle_shape`
  enforces the structural shape (non-empty classification ≤ 128 chars, confidence in [0, 1],
  ≤ 50 object alternatives, ≤ 200 string/object validation issues).
- `crates/store/src/research_profile.rs`: `validate_proposal_bundle` validates the bundle
  against the pinned profile's optional `proposal_bundle` schema
  (`classifications` vocabulary, `confidence_range`, `max_alternatives`,
  `max_validation_issues`).
- `research.extract_propose` and `research.appraise_draft` accept the four fields, validate
  them (422 on a malformed or out-of-schema bundle) and echo them in their outputs.
- Tests: `crates/actions/tests/research_profile_schema.rs`
  (`proposals_carry_the_rich_bundle_and_refuse_a_malformed_one`) and
  `crates/store/tests/research_tools.rs`
  (`proposal_bundle_validator_enforces_shape_and_profile_schema`).

### R20-P — extraction/appraisal acceptance gates (leftover, `@verify=R20.16`)

**Implemented (session 10, migration `0282_research_acceptance_gates.sql`).**

- Gates `GATE_EXTRACTION_ACCEPT` (`research.extraction.accept`, target
  `research_extraction_proposal/<id>`) and `GATE_APPRAISAL_JUDGE` (`research.appraisal.judge`,
  target `research_appraisal_draft/<id>`), added to the approval store's human-only gate list
  and to `apply_research_gate_effect_tx`: the approved gate writes the append-only outcome row
  (`extraction_acceptance_record_tx` / `appraisal_judgement_record_tx`,
  `extraction_acceptance_current_tx` / `appraisal_judgement_current_tx` in
  `crates/store/src/research_tooling.rs`) and enforces the seated authority: the approver must
  hold a seated `position_authority` approve grant for `research.extraction_accept` /
  `research.appraisal_judge` (`403 acceptance_authority_required`); the seeded
  `data_extractor` / `appraiser` positions carry those grants; `approvals.request` keeps
  refusing every `research.*` gate.
- Actions `research.extraction_accept` / `research.appraisal_judge` (decision `accepted |
  rejected`, optional note; open or return the one pending gate); process types
  `research_extraction.yaml` / `research_appraisal.yaml` list the action and describe the
  gate; walk catalog `/research/evidence` names both; census re-frozen (1,379 actions);
  catalogue/glossary for both outcome tables.
- Tests: `crates/store/tests/research_tools.rs`
  (`extraction_acceptance_and_appraisal_judgement_rows_are_append_only_outcomes`) and
  `crates/actions/tests/research_r20.rs`
  (`the_acceptance_gate_actions_open_one_pending_gate_and_validate_inputs`).

### R20-Q — contradiction reporting and Chain-of-Verification (leftover, `@verify=R20.17`)

**Implemented (session 10, migration `0283_research_verification_run.sql`).**

- `crates/store/src/research_claim.rs`: `contradictions_tx` returns the accepted claims of one
  protocol version that support and refute the same evidence row (pairs with both statements
  and content hashes, ordered by evidence id then claim ids); the append-only
  `research_verification_run` table records a Chain-of-Verification pass —
  `verification_run_create_tx` validates `items` (`[{question, answer, locators}]`, 1..=200),
  dedupes/sorts `evidence_ids`, resolves every evidence row and pins the canonical
  `evidence_set_hash` (`content_hash([{id, content_hash}])`); `_get_tx` / `_list_tx`.
- Actions `research.contradictions` (read) and `research.verification_run` (write); walk
  catalog `/research/evidence` names both; census re-frozen (1,381 actions); catalogue/glossary.
- Tests: `crates/store/tests/research_r19.rs`
  (`contradictions_are_reported_and_a_verification_pass_pins_its_evidence_set`) and
  `crates/actions/tests/research_r20.rs`
  (`the_contradiction_and_verification_actions_validate_inputs`).

### R20-R — released canonical-hash profile (leftover, `@verify=R20.18`)

**Implemented (session 10, no migration — store module + actions).**

- `crates/store/src/research_hash_profile.rs`: `PROFILE_ID` (`conveyor.research.canonical_hash`)
  `PROFILE_VERSION` 1, `HASH_ALGORITHM` `sha256`, the canonicalisation statement, the
  `PROFILE_PINS`, six conformance fixtures (`fixtures()`, `run_conformance_fixtures()`),
  `profile_definition()` / `profile_hash()`, `pin()` (`{"id","version"}`), `hash_value`,
  `verify_profile` and `verify` (unknown profile/version refused, fixtures re-run, expected
  hash compared).
- The pin (`hash_profile: {id, version}`) is recorded in the analysis manifest
  (`build_manifest_with_context`), the output manifest and compiled artifact
  (`build_output_manifest_with_context`, `build_artifact_tx`) and the evidence-snapshot
  manifest (`evidence_snapshot_manifest_tx`).
- Actions `research.hash_profile_get` and `research.hash_profile_verify` (read); walk catalog
  `/research/analysis` names both; census re-frozen (1,383 actions); `SCIENTIFIC-COMPAT.md`
  alignment section.
- Tests: `crates/store/tests/research_hash_profile.rs` (fixtures, canonical determinism,
  verification mismatch/unknown profile, manifest pin) and `crates/actions/tests/research_r20.rs`
  (`the_hash_profile_actions_report_the_profile_and_verify_a_hash`).

### R20-AUDIT — session-9 fresh adversarial audit fixes (confirmed defects)

The session-9 adversarial audit of the whole lane diff returned 17 confirmed findings. Fixed
in this slice (each with the code change recorded here; tests queued for deep validation):

- **Audit-1 stale protocol-lock approval** (`research_protocol.rs` `apply_protocol_lock_tx`):
  a lock approval for an older draft is refused when a newer version of the same protocol is
  already locked — the lock can no longer roll back to an older version.
- **Audit-2 publication policy from the current pin** (`research_output.rs`
  `output_profile_definition_tx` / `publish_check_tx`; `research.rs` sign-off gate effect):
  dual control, sign-off roles and role authorities come from the output's
  `template_profile_version_id` (fallback to the project pin only when absent), so
  repinning or activating a laxer profile after compilation cannot drop the gates.
- **Audit-3 unblinding seat set** (`research_screening.rs` `reviewer_seats_for_item_tx`):
  reviewer seats are the union of the item's assignments and its decisions — an assigned
  seat that has not decided cannot unblind or adjudicate its own item.
- **Audit-4 source_resolve display leak** (`research.rs`): both dedupe paths refuse with
  `409 rights_denied` when the matched source's rights forbid display.
- **Audit-6/7 screening principals and unblinded visibility** (`research.rs`):
  `screen_unblind` / `screen_adjudicate` refuse non-`user` principals
  (`403 screening_requires_human`); an unblinded or adjudicated conflict's decisions are
  visible only to the member who unblinded it, the holder of the unblinding seat, or anyone
  once the screening completed.
- **Audit-8 profile rights defaults** (`research.rs` `search_run` / `source_capture` /
  `import_create`): the pinned profile's `rights` block frames discovered-source
  registrations, document-anchored source captures and imported records (store:false refuses
  or quarantines).
- **Audit-10/11/12 completion, adjudication, dedupe races** (`research_screening.rs`
  `lock_protocol_version_tx`; `research_dedupe.rs`): decisions, unblinding, adjudication,
  screening completion, cluster proposal and resolution serialise on the protocol version row.
- **Audit-13 concurrent source_resolve** (`research.rs`): an advisory lock keyed on
  tenant + parsed identifier serialises resolve-then-register.
- **Audit-14 source_capture retry duplicates** (`research_evidence.rs`
  `evidence_find_matching_tx`; `research.rs`): an identical document/locator/hash capture
  reuses the existing evidence row.
- **Audit-16 validators fail open** (`research_profile.rs` `validate_profile_definition` /
  `publication_policy`): `dual_control: null`, non-object `rights` and malformed
  `economic_model` (`required` non-boolean, `inputs` non-array or non-string entries) are
  refused.
- **Audit-17 duplicate corpus members** (`research_corpus.rs` `corpus_add_member_tx`): the
  same target cannot join one corpus version twice.

- **Audit-5 indirect evidence rights** (`research.rs` `ensure_analysis_input_rights_tx`;
  `research_output.rs` `output_evidence_rights_tx`): observation and claim analysis inputs
  resolve to their evidence rows and document inputs to their linked research sources, and an
  output's analysis-run inputs collect observation/claim-referenced evidence too.
- **Audit-9 generated-draft document rights** (`research.rs`): `ensure_document_source_rights_tx`
  checks linked `research_source` rights snapshots (analysis-input and display) before a
  document body is sent to inference; `document_evidence_ids_tx` is uncapped.
- **Audit-15 database gate guards** (migration `0277_research_r20_gate_guards.sql`): BEFORE
  UPDATE triggers require an approved `research.observation.accept` /
  `research.claim.accept` gate on acceptance and an approved `research.output.publish` gate on
  publication.

Session 10 wrote deterministic tests for part of the audit set (stale protocol-lock approval,
fail-closed profile validators, 0277 observation/claim gate guards, duplicate corpus member,
indirect observation analysis-input rights — see `NEXT-SESSION.md` session-10 handoff).
Session 12 completed the backfill and deep-validated it: audit-2 pinned publication policy
(`research_output::pinned_publication_policy_survives_a_later_laxer_pin`), audit-3 unblinding
seat union (`research_r19::an_assigned_seat_that_has_not_decided_cannot_unblind_its_own_item`),
audit-4/6/7 `source_resolve` display leak and human-only unblind/adjudicate plus unblinded
visibility (`research_r20` actions), audit-5 output evidence collection behind indirect
analysis inputs (`research_output::output_evidence_rights_include_evidence_behind_indirect_analysis_inputs`),
audit-8 profile rights defaults on `search_run`/`source_capture`/`import_create`, audit-9
generated-draft document source rights, audit-10..13 protocol-version lock serialisation
(`research_r19::screening_mutations_serialise_on_the_protocol_version_row`) and concurrent
`source_resolve`, audit-14 idempotent `source_capture`. All suites compile and pass (store
`research_*` 157/157, actions `research_*` 114/114); see `NEXT-SESSION.md` session-12 handoff.

### R20 file-ownership map

- Store + migrations: `crates/store/src/research_*.rs`, `migrations/0277…`, store tests
  `research_r20_*.rs` and the existing research suites.
- Actions: `crates/actions/src/research.rs`, `crates/actions/tests/research_r20_*.rs`.
- Seed: `seed/toolkits/research.json`, `seed/tool_provenance.json`, `seed/organisation.json`,
  `seed/processes/types/research_*.yaml`.
- Docs + generated: `README.md`, `PLAN.md`, `SCIENTIFIC-COMPAT.md`, `served-spec.lock.json`
  (deferred), `docs/design/data/actions.json`, `docs/design/architecture/data-entities.json`,
  `docs/evidence/walk-*.json`, `docs/evidence/ui-parity.*`, `crates/walk-game/data/screens.json`,
  `apps/walk/data/world.json`.

**Validation (static-only, session 9):** see `NEXT-SESSION.md` session-9 handoff.

---

## Open questions (defaults recorded at capture)

1. **Research industry tenant.** Default: add industry `research` with tenant `research` in the
   seed (like AHTAPol/w2v); the same departments/jobs are installable into any tenant. Revisit if a
   tenant-installable pack row is preferred.
2. **Evidence review app fate.** **Decided (owner, 2026-12-22):** `apps/scientific` is kept and
   enhanced, never retired — the evidence-review family stays and is extended for compatibility
   with the research primitives (`SCIENTIFIC-COMPAT.md`).
3. **Blog ledger unification.** **Decided (owner, 2026-12-22):** not part of the research
   capability — blogs, videos and other artefacts are outputs of research; the blog ledger (0167)
   stays its own ledger.
4. **Legal governance seat holder.** Human decision; the lane prepares the position and the ADR
   evidence and never signs.
5. **Terminology broker.** Default: `research.mapping_*` claims first; a separate broker only if a
   measured consumer needs it (SPEC_LEGACY_KAG rule).
