-- 0262_research_brand_guideline.sql — R15-D of the research capability: the business
-- brand-fact citation link and the ordinary (non-canonical) legal guideline registry
-- (docs/plans/research-capability/README.md §4.7; PLAN.md § R15-D; tracking issue #3423).
--
--   strategy_brand_fact_research — one citation by a recorded brand fact of an accepted
--                                  research claim (and, optionally, one evidence row linked to
--                                  it) — the relation (supports, refutes, context) and who
--                                  cited it. Append-only; only an accepted research claim may
--                                  be cited. Modelled on strategy_claim_research (0255).
--   research_guideline           — one ordinary legal guideline entry (title, issuer,
--                                  jurisdiction, authority type, optional year, anchored to a
--                                  document or a research source): an ordinary-source registry
--                                  only. `canonicity` is pinned to `ordinary` — the canonical
--                                  regulatory model stays behind the regulatory ADR and the
--                                  denylist (crate::research_denylist).
--
-- Expand-only: two new tenant-scoped tables, one unique target on `strategy_brand_fact` for the
-- tenant-composite foreign key, the insert guard and the append-only triggers. Forward only:
-- never edit after this slice closes (CONTRACT §2).

-- ── strategy_brand_fact_research — a brand fact citing an accepted research claim ─────────
-- The tenant-scoped unique target a composite foreign key needs (the 0241 pattern).
ALTER TABLE strategy_brand_fact
    ADD CONSTRAINT strategy_brand_fact_tenant_id_key UNIQUE (tenant_id, id);

CREATE TABLE strategy_brand_fact_research (
    id                     uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id              uuid NOT NULL DEFAULT app_current_tenant(),
    strategy_brand_fact_id uuid NOT NULL,
    research_claim_id      uuid NOT NULL,
    research_evidence_id   uuid,
    relation               text NOT NULL DEFAULT 'supports'
                           CHECK (relation IN ('supports', 'refutes', 'context')),
    created_by             uuid,
    created_at             timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_brand_fact_research_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_brand_fact_research_brand_fact_fk
        FOREIGN KEY (tenant_id, strategy_brand_fact_id)
        REFERENCES strategy_brand_fact (tenant_id, id),
    CONSTRAINT strategy_brand_fact_research_research_claim_fk
        FOREIGN KEY (tenant_id, research_claim_id)
        REFERENCES research_claim (tenant_id, id),
    CONSTRAINT strategy_brand_fact_research_research_evidence_fk
        FOREIGN KEY (tenant_id, research_evidence_id)
        REFERENCES research_evidence (tenant_id, id),
    CONSTRAINT strategy_brand_fact_research_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT strategy_brand_fact_research_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX strategy_brand_fact_research_brand_fact_idx
    ON strategy_brand_fact_research (tenant_id, strategy_brand_fact_id, created_at, id);
CREATE INDEX strategy_brand_fact_research_research_claim_idx
    ON strategy_brand_fact_research (tenant_id, research_claim_id, created_at DESC, id DESC);
CREATE UNIQUE INDEX strategy_brand_fact_research_claim_only_key
    ON strategy_brand_fact_research (tenant_id, strategy_brand_fact_id, research_claim_id)
    WHERE research_evidence_id IS NULL;
CREATE UNIQUE INDEX strategy_brand_fact_research_claim_evidence_key
    ON strategy_brand_fact_research
        (tenant_id, strategy_brand_fact_id, research_claim_id, research_evidence_id)
    WHERE research_evidence_id IS NOT NULL;

ALTER TABLE strategy_brand_fact_research ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_brand_fact_research FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_brand_fact_research FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── citation guard: only an accepted research claim, and only its own evidence ────────────
CREATE FUNCTION guard_strategy_brand_fact_research_insert() RETURNS trigger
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

CREATE TRIGGER strategy_brand_fact_research_guard
    BEFORE INSERT ON strategy_brand_fact_research
    FOR EACH ROW EXECUTE FUNCTION guard_strategy_brand_fact_research_insert();

CREATE FUNCTION refuse_strategy_brand_fact_research_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a change is a new citation',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a changed research citation is a new brand_fact_cite_research call';
END;
$$;

CREATE TRIGGER strategy_brand_fact_research_immutable
    BEFORE UPDATE OR DELETE ON strategy_brand_fact_research
    FOR EACH ROW EXECUTE FUNCTION refuse_strategy_brand_fact_research_rewrite();

-- ── research_guideline — the ordinary (non-canonical) legal guideline registry ────────────
CREATE TABLE research_guideline (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    document_id         uuid,
    research_source_id  uuid,
    title               text NOT NULL CHECK (btrim(title) <> ''),
    issuer              text NOT NULL CHECK (btrim(issuer) <> ''),
    jurisdiction        text NOT NULL CHECK (btrim(jurisdiction) <> ''),
    authority_type      text NOT NULL DEFAULT '',
    published_year      integer CHECK (published_year IS NULL
                                       OR (published_year >= 1000 AND published_year <= 9999)),
    canonicity          text NOT NULL DEFAULT 'ordinary' CHECK (canonicity = 'ordinary'),
    meta                jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_guideline_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_guideline_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_guideline_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_guideline_document_fk FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_guideline_research_source_fk
        FOREIGN KEY (tenant_id, research_source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_guideline_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_guideline_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_guideline_anchor_check CHECK (
        document_id IS NOT NULL OR research_source_id IS NOT NULL
    )
);
CREATE INDEX research_guideline_project_idx
    ON research_guideline (tenant_id, project_id, created_at DESC, id DESC);
CREATE INDEX research_guideline_protocol_version_idx
    ON research_guideline (tenant_id, protocol_version_id, created_at DESC, id DESC);

ALTER TABLE research_guideline ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_guideline FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_guideline FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE FUNCTION refuse_research_guideline_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a correction is a new entry',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'an ordinary guideline entry is never edited; register a corrected entry';
END;
$$;

CREATE TRIGGER research_guideline_immutable
    BEFORE UPDATE OR DELETE ON research_guideline
    FOR EACH ROW EXECUTE FUNCTION refuse_research_guideline_rewrite();
