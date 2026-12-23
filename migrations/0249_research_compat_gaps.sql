-- 0249_research_compat_gaps.sql — R12 of the research capability: the two remaining
-- apps/scientific evidence-review compatibility primitives (SCIENTIFIC-COMPAT.md; PLAN.md § R12;
-- tracking issue #3423).
--
-- The four previously partial evidence-review families are closed on the kernel side:
--
--   research_evidence_snapshot — one immutable snapshot of a protocol version's accepted
--                                evidence spine (accepted observations, accepted claims and the
--                                evidence rows they rest on), pinned by a canonical manifest
--                                and its content hash. Append-only.
--   research_dedupe_run        — one recorded dedupe pass over a protocol version: the
--                                configuration, its content hash and the candidate/cluster
--                                counts the clusters hold. Append-only.
--
-- The `stages` and `research-objects` families need no table: `research.screen_stages` is a
-- projection over the screening assignments/decisions and `research.object_revise` routes to
-- the existing observation/claim supersession gates.
--
-- Both tables are tenant-scoped with ENABLE + FORCE RLS and tenant-composite FKs, and
-- append-only (the runtime grants revoke UPDATE/DELETE in scripts/grants-runtime.sql and the
-- trigger below refuses them at the database).
--
-- Expand-only: two new tenant-scoped tables and one immutability trigger function. Forward only:
-- never edit after this slice closes (CONTRACT §2).

-- ── research_evidence_snapshot — one immutable snapshot of the accepted evidence spine ───
CREATE TABLE research_evidence_snapshot (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id uuid NOT NULL,
    manifest            jsonb NOT NULL CHECK (jsonb_typeof(manifest) = 'object'),
    content_hash        text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    member_count        integer NOT NULL CHECK (member_count >= 0),
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_evidence_snapshot_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_evidence_snapshot_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_evidence_snapshot_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_evidence_snapshot_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_evidence_snapshot_protocol_idx
    ON research_evidence_snapshot (tenant_id, protocol_version_id, created_at DESC, id DESC);

ALTER TABLE research_evidence_snapshot ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_evidence_snapshot FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_evidence_snapshot FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_dedupe_run — one recorded dedupe pass over a protocol version ───────────────
CREATE TABLE research_dedupe_run (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id uuid NOT NULL,
    config              jsonb NOT NULL CHECK (jsonb_typeof(config) = 'object'),
    config_hash         text NOT NULL CHECK (config_hash ~ '^[0-9a-f]{64}$'),
    candidate_count     integer NOT NULL CHECK (candidate_count >= 0),
    cluster_count       integer NOT NULL CHECK (cluster_count >= 0),
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_dedupe_run_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_dedupe_run_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_dedupe_run_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_dedupe_run_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_dedupe_run_protocol_idx
    ON research_dedupe_run (tenant_id, protocol_version_id, created_at DESC, id DESC);

ALTER TABLE research_dedupe_run ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_dedupe_run FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_dedupe_run FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ───────────────────────
CREATE FUNCTION refuse_research_compat_gap_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a change is a new row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'an evidence snapshot and a dedupe run are immutable';
END;
$$;

CREATE TRIGGER research_evidence_snapshot_immutable
    BEFORE UPDATE OR DELETE ON research_evidence_snapshot
    FOR EACH ROW EXECUTE FUNCTION refuse_research_compat_gap_rewrite();

CREATE TRIGGER research_dedupe_run_immutable
    BEFORE UPDATE OR DELETE ON research_dedupe_run
    FOR EACH ROW EXECUTE FUNCTION refuse_research_compat_gap_rewrite();
