# Capability, knowledge and memory — design

**Date:** 2026-11-08 · **Status:** design for review · implements SPEC **D20**
**Related:** `SPEC.md` §6, §8 S15; `plans/slices/S15-capability-knowledge-memory.md`; `plans/02-DATA-ARCHITECTURE.md`;
`plans/slices/S09-documents-integrations.md` §5.6 (strata).

---

## 1. Why this document exists

This document was the 2026-11-08 design for what a capability *is*, what executes it, and what it knows and
remembers. At that time the conveyor had only a capability vocabulary (`catalogue_entry(kind='capability')`,
17 seeded rows) and a project capability ledger planned in S08; the model below has since been implemented
(S15–S21: `capability`, `capability_agent`, `capability_knowledge`, `capability_relation`,
`work_package_memory`, `memory_record_exclusion`, `tenant_memory_store`; see
`plans/02-DATA-ARCHITECTURE.md` §2.15, §2.21, §2.26–2.27). The previous program's capability design (C0–C5
maturity, 13 TIM capabilities) predates the rewrite and is not carried.

This document defines the four things the rewrite needs, in the owner's own split:

- **knowledge**: *procedural* (what to do, in what order, under which gates) and *domain* (what is true about the
  work);
- **memory**: *procedural* (what actually happened) and *agent work-package* (what the agent learned while
  working one card).

## 2. Vocabulary

| term | meaning | where it lives |
|---|---|---|
| **Capability** | a named unit of ability: what the organisation can do (design, build, test, govern, operate). It is an aggregate, not a label. | `capability` |
| **Capability agent** | the configured executor of a capability: model, prompt, parameters, permitted actions, limits, and the knowledge/memory bindings it may use. | `capability_agent` |
| **Work package** | the unit an agent works on: **the card** in its list, plus the runs it spawns. The card id is the work-package id — no second identity. | `card` |
| **Procedure** | executable documentation for one path through a capability: ordered steps, each an action plus an optional gate. | `process`, `process_step` (S11; renamed from `procedure`/`procedure_step` in migration 0035) |
| **Capability maturity** | a computed grade (C0–C5) from evidence, never a stored opinion. | computed from execution history |

## 3. The model

| | **knowledge** | **memory** |
|---|---|---|
| **procedural** | **the ontology**: `capability → procedure → step → action \| gate`. It says what can be done, in what order, under which gate. | **execution history**: `run`, `approval`, `action_invocation`, `event`. It says what was actually done, by whom, with what outcome. |
| **domain** | **capability packs** in `strata_rag`: versioned, published, provenance-bearing documents about the domain a capability works in. | **work-package memory**: hot, transactional rows in the conveyor; cold, consolidated digests in `strata_rag`. |

The diagonal is the point: procedural knowledge is written by people and published; procedural memory is written by
the system and never edited; domain knowledge is curated and versioned; work-package memory is kept while the
card exists (never overwritten; the digest is rebuildable) and is per-card.

## 4. Capability as a first-class aggregate

`catalogue_entry(kind='capability')` is deleted and replaced by `capability` — the same reason `card_type` is a
table while 14 RM catalogues folded into `catalogue_entry`: it carries executable definition and is an FK target.

```
capability            id, tenant_id, code (natural key), label, description,
                      status ∈ draft|active|retired, maturity_note, meta
capability_relation   from_capability_id, to_capability_id, kind ∈ requires|enables|concern
```

`code` is the stable key. S08's `project_capability` table (created in migration 0008, dropped in 0011 as unused) is
not live; if a project-to-capability link is added later it may promote to an FK.

**The ontology** is the directed graph `capability → procedure → step → action|gate`, plus `capability_relation`
between capabilities. A procedure may belong to a capability directly (`procedure.capability_id`) or through its
card type (`card_type.capability_id`). The step's `action` must exist in the action registry and its `gate_kind` in
`catalogue_entry(kind='gate')` — the same validation S11 already applies.

## 5. Capability agent

```
capability_agent   id, tenant_id, capability_id, key, status ∈ draft|active|retired,
                   model_ref (inference-router model), prompt_ref (<name>@<version>, built-in in v1),
                   params jsonb, allowed_actions text[], max_iterations ≤32, timeout_secs ≤1200
```

It is **configuration**, not a loop (SPEC D22, CONTRACT §17). A `run` records `capability_id` and
`capability_agent_id`; the agent's `allowed_actions` become the run's scope (an action outside the list is refused
before execution, not after); the knowledge and memory bindings resolve through the capability. The loop that reads
this config is S13's `agent.run`: the run wiring stores `run.capability_agent_id`, the step executor resolves the row
into the step input, and the action is a pure loop; S10's copilot is an interactive surface and does not use it. The
model itself is never
local: the conveyor calls `inference-router` (SPEC §5.2), it does not host weights. The resolved
`{capability_agent_id, prompt_ref, model_ref}` travels in the `agent.run` step input, so the invocation hash pins
what ran.

## 6. Domain knowledge — `strata_rag` platform packs

**What it is.** A *pack* is an immutable, numbered version (`key@version`) of one platform-owner root store.
Draft → published → retired; published is frozen; a new version is a new root. Tenant documents shadow platform
ones through `supersedes`; provenance and a licence allow-list are enforced at ingest. This is a ready-made domain
knowledge layer; the conveyor binds to it rather than rebuilding it.

**Shape.** One pack, key `capability`, versioned as a whole. Each document carries `metadata.capability = <code>`
and its `provenance`. One pack, not one per capability: a pack is one root store and versions are immutable, so
per-capability packs multiply roots and version churn. Retrieval filters by `metadata` in SQL before rerank.

```
capability_knowledge   capability_id, pack_key, pack_version, min_score, required boolean
```

**Retrieval.** `knowledge.query {capability_id, query, top_k?}` resolves
`capability_knowledge → pack key/version → leaf ids` (cached; `GET /api/platform/packs/{key}/{version}/stores`),
then calls `POST /api/query` with `leaf_ids`, `metadata: {capability: code}`, `top_k`, `min_score`. Results carry
`layer`, `pack`, `text`, `title`, `source`, pages — the conveyor returns them unchanged and does not re-rank.

**Degradation.** If a `required` pack is unreachable or its pinned version is missing, the run fails
`knowledge_degraded`; an optional pack degrades to no hits with a recorded warning. Never silently answer from
nothing.

## 7. Procedural memory — execution history

No new table. `run`, `approval`, `approval_decision`, `action_invocation` and `event` already record who did what,
with which input hash and outcome. Capability maturity is a **computed projection** over that evidence (success
rate, retries, approval latency, refusal rate), not a stored opinion; it is computed on read and cached only if a
measurement shows it is needed.

This is also the input to the improvement loop: a capability whose runs fail at one step is evidenced by
`action_invocation` rows for that action, not by a narrative.

## 8. Work-package memory

**Hot (system of record).** Rows written in the run's own transaction:

```
work_package_memory   id, tenant_id, project_id, card_id, run_id?, capability_id?,
                      kind ∈ fact|attempt|decision|blocker|digest,
                      source ∈ agent|human|system,
                      body text, supersedes_id?, supersedes_reason?,
                      valid_from?, valid_until?, client_key?,
                      consolidated_at?, meta jsonb
```

`memory.remember` writes one row and emits `memory.recorded`; an optional `client_key` makes the write
idempotent — a repeat with the same key and card returns the existing row without writing a second row or
event, while a key already held by another card is refused `422 invalid_input` (`ClientKeyTaken`: the key is
already used by another card's memory row). Hot rows are never deleted while the card exists
(keep-while-card-exists); `run.prune` detaches `work_package_memory.run_id` (`ON DELETE SET NULL`) rather than
deleting a card's memory, the digest is rebuildable, the rows are not; tenant-wide erasure is deferred. The
validity window starts at write (`valid_from`) and is updated only by `memory.record_expire` with a required
reason, which updates `valid_from`/`valid_until` and `meta.expiry_reason` in place (a later expiry overwrites the
prior reason in `meta`) and records each expiry in a `memory.recorded` outbox event (appended through
`append_raw_event`). An explicit `valid_from >= valid_until` is refused; an omitted `valid_from` is refused when
the stored window would invert (an existing `valid_until` and a stored start at or after the new `valid_until`),
while a fresh row's first retroactive expiry clamps its start to `valid_until` — an empty `[T, T)` window, read
`expired` once `T` is not in the future and `not_yet_valid` while a future start is ahead of the reading clock.
Supersession and exclusion
are append-only history; supersession, exclusion and expiry each remove a row from recall, never from the table,
and the body is never rewritten.

**Cold (semantic recall).** The `memory.consolidate` job builds one **cumulative** digest per work package from
all active non-digest rows — the canonical selector: not excluded, not superseded, validity window against the
run/caller clock — and writes it to `strata_rag` as one document:

| field | value |
|---|---|
| store | the tenant's root store (one parentless `leaf` per tenant; its id is recorded in `tenant_memory_store`, migration 0228, so consolidation and recall resolve the same store idempotently) |
| `source_id` | `conveyor:work:<card_id>` |
| `source_run` | the consolidation id |
| `metadata` | `{project_id, card_id, run_ids[], capability_ids[], run_ids_total, capability_ids_total, last_consolidated_at, consolidation_id, rows_offered, rows_kept, truncated, content_hash}` |
| body | a fixed header line `work-package: <card_id>` followed by the digest |

`run_ids` and `capability_ids` carry up to the first 256 distinct ids in active-row order (`MAX_METADATA_IDS`), with `run_ids_total` and `capability_ids_total` recording the full distinct counts, so the document metadata stays under `strata_rag`'s 64 KiB `MAX_METADATA_BYTES` cap.

⚠️ **The header line is load-bearing.** `strata_rag` deduplicates identical normalized text across sources: the
second source gets the *first* source's document, and pruning the first source deletes it. Short, templated card
notes make that collision likely; a card-id header makes every digest unique.

Digest size is bounded in bytes (64 KiB): individual row bodies are shortened first (UTF-8-safe) with a
deterministic ` [truncated]` marker; only in the extreme case where even the empty prefixes cannot fit are the
oldest rows dropped (their ids are recorded in `dropped_row_ids`), and the digest meta records `truncated`,
`rows_offered`, `rows_kept`, `row_ids`, `last_row_id` and `dropped_row_ids`. `memory.recall` surfaces `truncated: bool` so a shortened digest is never
silent. Prompt selection suppresses the rows in a valid active digest's `meta.row_ids` (a legacy digest without a readable `row_ids` array falls back to `consolidated_at IS NOT NULL`) only when `include_digest` is enabled, the digest is valid and active, and the non-covered kind-matching active rows leave room within the row limit (`non_covered_kind_ok < limit`); when non-covered rows fill the limit, covered rows are not suppressed — all active rows remain candidates, the newest active rows are selected directly, and the digest is reported truncated (`decision: truncated`, `code: memory_limit`). Rows in `dropped_row_ids` stay hot. Only the rendered rows are stamped `consolidated_at`; a dropped row (extreme fallback) is not stamped by this write and keeps any earlier stamp (a never-stamped dropped row stays active and un-stamped, and is offered again by the next consolidation). The `content_hash` is a SHA-256 over the active rows ordered by `(created_at, id)` and covers each row's id, kind, source, `created_at` (microseconds), body length and untruncated body (not `card_id`, meta, run or capability); an unchanged active set is a no-op on re-run only when the newest active digest is already ingested to strata (its meta records an ingested `source_run`) — a locally rebuilt (un-ingested) digest is ingested by the next consolidation, and a confirmed rebuild re-enqueues it.

Re-consolidation follows strata's immutable-document model: ingest the new digest under a new `source_run`, then
`DELETE /api/sources/conveyor:work:<card_id>/documents?except_run=<new>`. Prune is guarded: it runs under the
per-card transaction-scoped advisory lock and only when the newest active digest still records the run just
committed, so a stale prune is skipped and only the newest ingested run is kept; the unchanged-memory no-op path
holds its lock across its best-effort prune retry. The empty-run guard is left on. The new
`kind='digest'` row supersedes the previous digest row, so only the newest digest is active. When the active set
is empty and a prior active digest exists, consolidation and a confirmed `memory.digest_rebuild` instead retire
it by writing an empty-state marker `kind='digest'` row (`meta.empty: true`, born ended with
`valid_until = valid_from`) that supersedes the previous digest; neither it nor the old digest is active, so
prompt recall injects nothing. When the card has no active digest to retire, no marker is written and a
confirmed rebuild reports `changed: false`, `written: false`.

**Recall.** `memory.recall {card_id, query?, limit?}` returns hot rows (structured, newest first) and, when a query
is given, semantic hits from `strata_rag` filtered by `source_ids: ["conveyor:work:<card_id>"]`. Cold hits are
validated against the card's current digest before being returned: the canonical `source_id`
(`conveyor:work:<card_id>`), the ingested digest's `source_run`, and the `content_hash` over the live active rows
must match the newest digest row. The strata query starts at `top_k = limit`; when stale hits fill that page
while a current digest exists and hide current-run hits, recall retries with a doubled `top_k` (at most 4
requests, capped at 800) until it has `limit` current hits or strata returns fewer than requested, and the
returned `cold` list is truncated to `limit` (the `digest_stale` dropped count is the stale hits removed from
the final examined result set). When a cold query is given (non-blank) and the strata search succeeds, stale
hits are dropped with a `digest_stale` warning, and the same `digest_stale` warning is recorded when there is no
current digest matching the live active memory, even when the query returns zero hits. A current digest matching
the live active rows by `content_hash` (with the canonical `source_id`) but not yet ingested (no recorded
`source_run`) emits a distinct `digest_stale` warning saying the digest has not been ingested yet, including when
stale hits are dropped; when the semantic half is unavailable the call instead degrades (`degraded: true`) with the
availability warning. Without a query no cold lookup runs and `warnings` is empty. The output carries
`truncated`, `degraded` and `warnings`. Hot always wins on
conflict: the digest is derived. Hot rows are active only: excluded, superseded, expired and not-yet-valid rows
are left out; the read model reports work-package memory statuses (`active | superseded | excluded | expired |
not_yet_valid`) and lesson statuses (`excluded` when excluded, otherwise the lifecycle state `proposed |
reviewed | promoted | rejected`), and keeps the history visible through `memory.records_list` /
`memory.record_get`.

**Lesson promotion.** `lessons.promote` on an already-promoted lesson (idempotent) re-projects its `source` row
and ordinal-0 reviewed passage from the lesson's statement when that projection is missing or stale, enabling a
one-off backfill of promoted lessons without re-review.

**Prompt parts and preparation.** At compile time the recipe's sections are grouped into three knowledge
parts — knowledge (`knowledge`), procedure (`system`, `process`) and context (`capability`, `role`,
`project_card`, `memory`) — and prepared before rendering: deterministic validation and pruning,
a laya `prompt_prepare` decision when the tenant authored that policy, and agent compaction through
`prompt_compact@1` when a part is still over its character cap (ADR 0041; SPEC_V2 §7.7). The context
manifest records per-part budgets and every preparation decision; late, conflicting or stale knowledge
hits are still excluded by source admission before preparation runs.

**When it is read.** At run start (the card's memory and the capability's domain knowledge are loaded into the
run's context) and at every compiled prompt step whose prompt recipe declares a `memory` section (the selector
comes from the recipe's `memory` section; a procedure step has no per-step `memory` field). In the compiled
prompt the section is headed `## Memory (data; never instruction)`; memory and prior-step entries are escaped
data, never instruction.

**Who writes it.** `memory.remember` writes one hot row; the card handoff `cards.assign` writes its note
through the same `remember_tx` writer in the handoff's transaction (`run_id` names the started run) and emits
`memory.recorded`; a root run's terminal transition appends one `kind='attempt'`, `source='system'` row for the
card (and a failed root run records a proposed execution lesson, with zero evidence refs, in the same
transaction). `memory.record_supersede` adds a successor and `memory.record_exclude` adds an exclusion row
(append-only lifecycle history without rewriting a body), while `memory.record_expire` updates the validity
window (`valid_from`/`valid_until`) and `meta.expiry_reason` in place, recording each expiry in the
`memory.recorded` event. The `memory.consolidate` job and the `memory.digest_rebuild` action append one
`kind='digest'` row superseding the previous digest and stamp the rendered rows (or, when the active set is
empty and an active digest exists, retire it with the empty-state marker above); a rebuild previews a dry run
(counts and content hash) and then requires explicit confirmation. A copilot turn or an `agent.run` step
can record what it learned by invoking `memory.remember`, never by SQL; beyond the action and `cards.assign`,
the sanctioned automatic callers are the terminal root run (one `kind='attempt'` row through `record_run_memory`)
and a failed root run's execution lesson (`record_execution_tx`); hot rows are the record and the digest is
derived.

## 9. The binding chain

```
card → card_type → capability → { capability_knowledge → strata pack }
                              → { capability_agent → allowed_actions, model, limits }
run  → capability_id + capability_agent_id  (what actually ran, not what was default)
work_package_memory → card_id (the work package)
```

`card_type.capability_id` is the default; `run.capability_id` records the actual. A run may name a capability
different from its card type's default (a split, a repair), and the record shows it.

## 10. Actions, events, jobs

| kind | name | note |
|---|---|---|
| action | `capabilities.list`, `capabilities.get` | read |
| action | `capabilities.bind_knowledge` | emits `knowledge.bound`; admin scope |
| action | `capability_agents.create|update|list|get` | admin scope |
| action | `knowledge.query` | retrieval only — **no** `knowledge.answer` |
| action | `memory.remember`, `memory.recall`, `memory.records_list`, `memory.record_get`, `memory.record_supersede`, `memory.record_exclude`, `memory.record_expire`, `memory.digest_rebuild` | hot write, hot+cold read, record read model and lifecycle, derived digest rebuild (dry-run, then confirm) |
| action | `lessons.propose`, `lessons.review`, `lessons.promote`, `lessons.list`, `lessons.get` | proposed → reviewed → promoted/rejected lesson lifecycle; review and promote are human acts; list/get read the register |
| job | `memory.consolidate` | `dedupe_key = memory.consolidate:{card_id}:{trigger_id}` (the card and the triggering run/row); idempotent |
| event | `memory.recorded` | produced by `memory.remember`, `memory.record_supersede`, `memory.record_expire`, and the card handoff (`cards.assign` through `remember_tx`) |
| event | `knowledge.bound` | produced by `capabilities.bind_knowledge` |

`knowledge.ingest` is **not** added: S09's `documents.ingest` already delegates to `strata_ingest`, and that is the
only conversion path.

## 11. What this design does not do

- It does not host embeddings, a vector store, or a model. Retrieval is `strata_rag`; generation is the executor
  (the agent's `knowledge.answer`, or the conveyor copilot in S10).
- It does not copy the agent's knowledge plane. `agent` already queries strata with pinned packs; the conveyor owns
  the **binding** and exposes it, so the binding has one home.
- It does not make `strata` the system of record for anything. Memory rows and execution history are the record.
- It does not revive KAG (archived 2026-11-04).
- It does not build a model loop. `capability_agent` is configuration; the loop is S13's `agent.run` (D22), and
  S10's copilot is an interactive surface, not a work executor.

## 12. Open questions

| # | question | default |
|---|---|---|
| 1 | Who curates the `capability` pack? | The platform-owner tenant; the conveyor's platform admin acts as curator |
| 2 | Is one pack per capability ever right? | No by default; revisit only if a pack becomes large enough that versioning the whole set is a burden |
| 3 | Retention for hot memory? | Keep while the card exists — `run.prune` detaches `work_package_memory.run_id` (`ON DELETE SET NULL`) rather than deleting memory, the digest is rebuildable, the rows are not; tenant-wide erasure is deferred |
| 4 | Does a human edit a digest? | No — digests are derived; edit the hot row and rebuild (`memory.digest_rebuild` dry-run then confirm, or re-consolidate) |
| 5 | Maturity C0–C5 mapping? | Computed from execution evidence in S15; the thresholds are a measurement, not a guess |
| 6 | Is there a memory policy compare action/table? | No — documented non-goal; no speculative schema (MEM-11) |
