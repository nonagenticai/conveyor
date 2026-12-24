-- 0282_research_acceptance_gates.sql — R20-P of the research capability (conformance leftover
-- of the session-8 source-delta register; PLAN.md § R20-P; tracking issue #3423): the
-- extraction-acceptance and appraisal-judgement gates.
--
-- The research project type declares five phase gates; `extraction_accepted` and
-- `appraisal_judged` were catalogue metadata without an enforcement row. Two human-only
-- approval gates close that gap:
--
--   research.extraction.accept  on `research_extraction_proposal/<id>` — the acceptance or
--                               rejection of one extraction proposal;
--   research.appraisal.judge    on `research_appraisal_draft/<id>` — the judgement of one
--                               appraisal draft.
--
-- The effect of an approved gate is the append-only outcome row below, written inside
-- `approvals.decide`'s transaction by `apply_research_gate_effect_tx`. The latest row per
-- proposal/draft wins; an audit trail is kept.
--
--   research_extraction_acceptance — one append-only extraction acceptance row (tenant-scoped).
--   research_appraisal_judgement   — one append-only appraisal judgement row (tenant-scoped).
--
-- Tenant-scoped with ENABLE + FORCE RLS; append-only (the runtime grants revoke UPDATE/DELETE
-- and the triggers below refuse them at the database).
--
-- Expand only: two new tenant-scoped tables and two immutability trigger functions.
-- Forward only: never edit after this slice closes (CONTRACT §2).

CREATE TABLE research_extraction_acceptance (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    proposal_id uuid NOT NULL,
    decision    text NOT NULL CHECK (decision IN ('accepted', 'rejected')),
    approval_id uuid NOT NULL,
    note        text NOT NULL DEFAULT '',
    decided_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_extraction_acceptance_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_extraction_acceptance_proposal_fk FOREIGN KEY (tenant_id, proposal_id)
        REFERENCES research_extraction_proposal (tenant_id, id),
    CONSTRAINT research_extraction_acceptance_approval_fk FOREIGN KEY (approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_extraction_acceptance_decided_by_fk FOREIGN KEY (decided_by)
        REFERENCES app_user (id),
    CONSTRAINT research_extraction_acceptance_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_extraction_acceptance_proposal_idx
    ON research_extraction_acceptance (tenant_id, proposal_id, created_at DESC, id DESC);

ALTER TABLE research_extraction_acceptance ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_extraction_acceptance FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_extraction_acceptance FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE research_appraisal_judgement (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    draft_id    uuid NOT NULL,
    decision    text NOT NULL CHECK (decision IN ('accepted', 'rejected')),
    approval_id uuid NOT NULL,
    note        text NOT NULL DEFAULT '',
    decided_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_appraisal_judgement_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_appraisal_judgement_draft_fk FOREIGN KEY (tenant_id, draft_id)
        REFERENCES research_appraisal_draft (tenant_id, id),
    CONSTRAINT research_appraisal_judgement_approval_fk FOREIGN KEY (approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_appraisal_judgement_decided_by_fk FOREIGN KEY (decided_by)
        REFERENCES app_user (id),
    CONSTRAINT research_appraisal_judgement_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_appraisal_judgement_draft_idx
    ON research_appraisal_judgement (tenant_id, draft_id, created_at DESC, id DESC);

ALTER TABLE research_appraisal_judgement ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_appraisal_judgement FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_appraisal_judgement FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_extraction_acceptance_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: an extraction acceptance is an append-only fact',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a new decision is a new research.extraction.accept gate';
END;
$$;

CREATE TRIGGER research_extraction_acceptance_immutable
    BEFORE UPDATE OR DELETE ON research_extraction_acceptance
    FOR EACH ROW EXECUTE FUNCTION refuse_research_extraction_acceptance_rewrite();

CREATE FUNCTION refuse_research_appraisal_judgement_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: an appraisal judgement is an append-only fact',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a new judgement is a new research.appraisal.judge gate';
END;
$$;

CREATE TRIGGER research_appraisal_judgement_immutable
    BEFORE UPDATE OR DELETE ON research_appraisal_judgement
    FOR EACH ROW EXECUTE FUNCTION refuse_research_appraisal_judgement_rewrite();
