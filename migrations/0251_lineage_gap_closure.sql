-- 0251_lineage_gap_closure.sql — WP-S1 (A3): close the two open data-lineage gaps in
-- docs/design/architecture/data-lineage-gaps.json.
--
-- Forward only: never edited after this slice closes (migrations/README.md).
--
-- 1. fetched_not_persisted_leaf_ids — `knowledge.query` fetched each contributing pack's
--    leaf_ids from strata_rag into memory and recorded only pack/hit counts. This migration
--    adds the append-only `knowledge_retrieval_leaf` table: one row per
--    (retrieval, pack_key, pack_version, leaf_id), tenant-scoped with ENABLE + FORCE RLS and
--    one tenant_isolation policy, a tenant-composite FK to the retrieval row (ON DELETE
--    CASCADE) and a tenant FK. `knowledge.query` writes the rows in the retrieval transaction
--    and the lineage read model exposes knowledge_retrieval -> knowledge_leaf ->
--    strata_pack (`fetched_leaf`, `leaf_in_pack`) evidence edges.
--
-- 2. loose_ledger_references — close what can honestly be a database constraint, and name
--    the rest as a typed read-model boundary (never claimed as an FK that does not exist):
--    * single-target ledger UUID references gain tenant-composite FKs, NOT VALID (the 0239
--      pattern: legacy rows stay readable, every new write is checked):
--        eval_trace.eval_run_id     -> eval_run (tenant_id, id) ON DELETE CASCADE
--        knowledge_retrieval.run_id -> run (tenant_id, id) ON DELETE SET NULL (run_id)
--    * typed shape checks, NOT VALID where a legacy row may predate the shape:
--        event.aggregate_type non-blank; audit_event.resource_id paired with a non-blank
--        resource_type; action_invocation.trace_id trimmed non-blank; runner_artefact.object_key
--        a relative, trimmed, non-parent-escaping object key; document.external_ref trimmed
--        non-blank; development_closure's pinned external reference columns non-blank.
--    * polymorphic references (event.aggregate_id keyed by event.aggregate_type,
--      audit_event.resource_id keyed by audit_event.resource_type), the correlation id
--      action_invocation.trace_id, external-store references (runner_artefact.object_key,
--      document.external_ref), the deliberate no-FK boundaries (knowledge_retrieval.capability_id
--      from 0104; inference_call.run_id, a caller-supplied UsageContext attribution that must
--      keep recording calls whose run row is absent or already pruned by run.prune) and
--      development_* evidence are validated by the lineage read model's typed reference
--      registry (crates/store/src/lineage.rs `REFERENCE_REGISTRY`). No FK is claimed for them.
--
-- Expand-only: one new table, additive unique target on knowledge_retrieval (backing the
-- composite FK; every existing row satisfies it), additive NOT VALID constraints that old
-- rows satisfy in shape, and three supporting indexes. No existing row is rewritten, no
-- table/column is dropped or renamed, and no RLS policy is removed or narrowed. The new
-- table inherits the schema-wide runtime GRANT in scripts/grants-runtime.sql; no GRANT or
-- REVOKE statement is written here.

-- ── knowledge_retrieval_leaf — persisted fetched leaf ids ────────────────────────────────
-- The tenant-composite FK target on knowledge_retrieval (PK on id alone cannot back a
-- (tenant_id, id) FK). Additive and satisfied by every existing row.
ALTER TABLE knowledge_retrieval
    ADD CONSTRAINT knowledge_retrieval_tenant_id_key UNIQUE (tenant_id, id);

CREATE TABLE knowledge_retrieval_leaf (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    retrieval_id  uuid NOT NULL,
    pack_key      text NOT NULL,
    pack_version  int NOT NULL,
    leaf_id       uuid NOT NULL,
    created_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT knowledge_retrieval_leaf_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT knowledge_retrieval_leaf_retrieval_fk
        FOREIGN KEY (tenant_id, retrieval_id)
        REFERENCES knowledge_retrieval (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT knowledge_retrieval_leaf_pack_key_not_blank
        CHECK (btrim(pack_key) <> ''),
    CONSTRAINT knowledge_retrieval_leaf_pack_version_check
        CHECK (pack_version > 0),
    CONSTRAINT knowledge_retrieval_leaf_slot_key
        UNIQUE (tenant_id, retrieval_id, pack_key, pack_version, leaf_id)
);
CREATE INDEX knowledge_retrieval_leaf_retrieval_idx
    ON knowledge_retrieval_leaf (tenant_id, retrieval_id, pack_key, pack_version);
CREATE INDEX knowledge_retrieval_leaf_leaf_idx
    ON knowledge_retrieval_leaf (tenant_id, leaf_id, pack_key);

ALTER TABLE knowledge_retrieval_leaf ENABLE ROW LEVEL SECURITY;
ALTER TABLE knowledge_retrieval_leaf FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON knowledge_retrieval_leaf FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── loose ledger references closed by typed foreign keys ─────────────────────────────────
-- NOT VALID: legacy rows are not scanned and stay readable; every INSERT/UPDATE is checked.
-- ON DELETE SET NULL (run_id) clears only the run column on the composite FK (PostgreSQL
-- column-list form, the 0209/0249 pattern) so the append-only ledger outlives run.prune
-- without NULLing tenant_id. inference_call.run_id is deliberately NOT an FK: the ledger
-- records caller-supplied UsageContext attribution even when the run row is absent or pruned.
ALTER TABLE eval_trace
    ADD CONSTRAINT eval_trace_eval_run_fk
        FOREIGN KEY (tenant_id, eval_run_id)
        REFERENCES eval_run (tenant_id, id) ON DELETE CASCADE NOT VALID;

ALTER TABLE knowledge_retrieval
    ADD CONSTRAINT knowledge_retrieval_run_fk
        FOREIGN KEY (tenant_id, run_id)
        REFERENCES run (tenant_id, id) ON DELETE SET NULL (run_id) NOT VALID;

CREATE INDEX knowledge_retrieval_run_idx
    ON knowledge_retrieval (tenant_id, run_id)
    WHERE run_id IS NOT NULL;

-- ── loose ledger references closed by typed checks ───────────────────────────────────────
-- Polymorphic discriminator shapes: a blank discriminator can never name a target.
ALTER TABLE event
    ADD CONSTRAINT event_aggregate_type_not_blank
        CHECK (btrim(aggregate_type) <> '') NOT VALID;

-- A resource id must be paired with the resource type that names its table (the id itself
-- remains polymorphic and is resolved by the lineage registry, never by a single-table FK).
ALTER TABLE audit_event
    ADD CONSTRAINT audit_event_resource_type_pair
        CHECK (
            resource_id IS NULL
            OR (resource_type IS NOT NULL AND btrim(resource_type) <> '')
        ) NOT VALID;

-- The correlation id is a trimmed, non-blank key; it resolves through the recorded
-- correlation columns (inference_call.trace_id, conversation_turn.trace_id, run:<uuid>).
ALTER TABLE action_invocation
    ADD CONSTRAINT action_invocation_trace_id_shape
        CHECK (
            trace_id IS NULL
            OR (trace_id = btrim(trace_id) AND btrim(trace_id) <> '')
        ) NOT VALID;

-- The MinIO object key is relative, trimmed and cannot escape the bucket namespace by `..`;
-- its content identity is the recorded sha256 (the object bytes live outside SQL).
ALTER TABLE runner_artefact
    ADD CONSTRAINT runner_artefact_key_shape
        CHECK (
            object_key = btrim(object_key)
            AND object_key !~ '^/'
            AND object_key !~ '(^|/)\.\.(/|$)'
        ) NOT VALID;

-- document.external_ref names a strata ingest id / <store_id>/<job_id> or an external URL;
-- blank/whitespace padding is not a reference.
ALTER TABLE document
    ADD CONSTRAINT document_external_ref_shape
        CHECK (
            external_ref IS NULL
            OR (external_ref = btrim(external_ref) AND external_ref <> '')
        ) NOT VALID;

-- development_closure pins the externally resolved delivery references (GitHub PR URL, CI
-- run id, merge SHA, deployed digest); each is a non-blank recorded reference.
ALTER TABLE development_closure
    ADD CONSTRAINT development_closure_reference_shape
        CHECK (
            btrim(lane) <> ''
            AND btrim(pr_url) <> ''
            AND btrim(ci_run_id) <> ''
            AND btrim(merge_sha) <> ''
            AND btrim(deployed_digest) <> ''
        ) NOT VALID;

-- Supporting indexes for the lineage correlation and run lookups.
CREATE INDEX inference_call_trace_idx
    ON inference_call (tenant_id, trace_id)
    WHERE trace_id IS NOT NULL;
CREATE INDEX conversation_turn_trace_idx
    ON conversation_turn (tenant_id, trace_id)
    WHERE trace_id IS NOT NULL;
