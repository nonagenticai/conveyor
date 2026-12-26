-- 0255_research_consumers.sql — R9-A of the research capability: the strategy_claim consumer of
-- accepted research claims and evidence (docs/plans/research-capability/README.md §4.7;
-- PLAN.md § R9; tracking issue #3423).
--
-- A strategy claim cites accepted research claims (and, optionally, a specific evidence row of
-- that claim) through an append-only tenant-scoped link table. The strategy claim's own
-- `source_document_id` stays required; the link adds the typed research basis without changing
-- the approval lifecycle. Only an accepted research claim (`research_claim.state = 'accepted'`)
-- may be cited, and a named evidence row must be linked to that claim in `research_claim_evidence`.
-- Both rules are checked by the action layer for a typed refusal and by the insert guard below
-- as the database backstop.
--
--   strategy_claim_research — one citation of an accepted research claim / evidence row by a
--                             strategy claim (relation supports | refutes | context).
--
-- Expand-only: one new tenant-scoped table, one unique target on `strategy_claim` for the
-- tenant-composite foreign key, the insert guard and the append-only trigger. Forward only:
-- never edit after this slice closes (CONTRACT §2).

-- The tenant-scoped unique target a composite foreign key needs (the 0241 pattern).
-- The ICP/GTM migration (0259) adds the same target earlier when the architecture buildout
-- migrations are present; add it only when absent (the 2026-12-25 merge renumbered this lane
-- after main's 0247-0266).
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
         WHERE conrelid = 'strategy_claim'::regclass
           AND conname = 'strategy_claim_tenant_id_key'
    ) THEN
        ALTER TABLE strategy_claim ADD CONSTRAINT strategy_claim_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
END $$;

CREATE TABLE strategy_claim_research (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    strategy_claim_id    uuid NOT NULL,
    research_claim_id    uuid NOT NULL,
    research_evidence_id uuid,
    relation             text NOT NULL DEFAULT 'supports'
                         CHECK (relation IN ('supports', 'refutes', 'context')),
    created_by           uuid,
    created_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_claim_research_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_claim_research_strategy_claim_fk
        FOREIGN KEY (tenant_id, strategy_claim_id)
        REFERENCES strategy_claim (tenant_id, id),
    CONSTRAINT strategy_claim_research_research_claim_fk
        FOREIGN KEY (tenant_id, research_claim_id)
        REFERENCES research_claim (tenant_id, id),
    CONSTRAINT strategy_claim_research_research_evidence_fk
        FOREIGN KEY (tenant_id, research_evidence_id)
        REFERENCES research_evidence (tenant_id, id),
    CONSTRAINT strategy_claim_research_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT strategy_claim_research_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX strategy_claim_research_strategy_claim_idx
    ON strategy_claim_research (tenant_id, strategy_claim_id, created_at, id);
CREATE INDEX strategy_claim_research_research_claim_idx
    ON strategy_claim_research (tenant_id, research_claim_id, created_at DESC, id DESC);
-- One citation per (strategy claim, research claim) without an evidence row, and one per
-- (strategy claim, research claim, evidence row) with one. Two partial unique indexes because a
-- plain unique over a nullable column treats every NULL as distinct.
CREATE UNIQUE INDEX strategy_claim_research_claim_only_key
    ON strategy_claim_research (tenant_id, strategy_claim_id, research_claim_id)
    WHERE research_evidence_id IS NULL;
CREATE UNIQUE INDEX strategy_claim_research_claim_evidence_key
    ON strategy_claim_research (tenant_id, strategy_claim_id, research_claim_id, research_evidence_id)
    WHERE research_evidence_id IS NOT NULL;

ALTER TABLE strategy_claim_research ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_claim_research FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_claim_research FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── citation guard: only an accepted research claim, and only its own evidence ────────────
CREATE FUNCTION guard_strategy_claim_research_insert() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    claim_state text;
BEGIN
    SELECT state INTO claim_state
      FROM research_claim
     WHERE tenant_id = NEW.tenant_id AND id = NEW.research_claim_id;
    IF claim_state IS NULL THEN
        RAISE EXCEPTION 'research claim % does not exist in this tenant', NEW.research_claim_id
            USING ERRCODE = '23503';
    END IF;
    IF claim_state <> 'accepted' THEN
        RAISE EXCEPTION 'research claim % is %; only an accepted research claim can be cited',
            NEW.research_claim_id, claim_state
            USING ERRCODE = '23514',
                  HINT = 'accept the research claim through its human-only gate first';
    END IF;
    IF NEW.research_evidence_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM research_claim_evidence
         WHERE tenant_id = NEW.tenant_id
           AND claim_id = NEW.research_claim_id
           AND evidence_id = NEW.research_evidence_id
    ) THEN
        RAISE EXCEPTION 'evidence % is not linked to research claim %',
            NEW.research_evidence_id, NEW.research_claim_id
            USING ERRCODE = '23514',
                  HINT = 'name the claim without an evidence id, or an evidence linked to it';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER strategy_claim_research_guard
    BEFORE INSERT ON strategy_claim_research
    FOR EACH ROW EXECUTE FUNCTION guard_strategy_claim_research_insert();

-- ── append-only rows: refuse UPDATE and DELETE at the database too ───────────────────────
CREATE FUNCTION refuse_strategy_claim_research_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a change is a new citation',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a changed research citation is a new strategy.claim_cite_research call';
END;
$$;

CREATE TRIGGER strategy_claim_research_immutable
    BEFORE UPDATE OR DELETE ON strategy_claim_research
    FOR EACH ROW EXECUTE FUNCTION refuse_strategy_claim_research_rewrite();
