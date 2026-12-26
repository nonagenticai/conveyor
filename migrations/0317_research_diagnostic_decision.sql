-- 0280_research_diagnostic_decision.sql — R20-C of the research capability (S3 of the session-8
-- source-delta register; PLAN.md § R20-C; tracking issue #3423): the analysis `use_mode` and the
-- human diagnostic decision.
--
-- An analysis spec and its runs carry `use_mode`:
--
--   exploratory  a diagnostic analysis; it may never compile or publish an output;
--   publication  an analysis intended for publication; it may compile or publish an output
--                only after its current diagnostic decision is `accepted`.
--
-- `research_diagnostic_decision` is the append-only diagnostic verdict of a person on one
-- analysis run (`unreviewed | accepted | rejected`): the latest row per run wins, absence means
-- `unreviewed`, and a `rejected` decision is terminal for its run (a corrected analysis is a
-- new run). `research.output_compile` and publication refuse a run that is exploratory or not
-- accepted.
--
--   research_diagnostic_decision — one append-only diagnostic decision row (tenant-scoped).
--
-- Tenant-scoped with ENABLE + FORCE RLS; append-only (the runtime grants revoke UPDATE/DELETE
-- and the trigger below refuses them at the database).
--
-- Expand only: two columns with defaults (existing specs/runs read as `exploratory`), one new
-- tenant-scoped table and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_analysis_spec
    ADD COLUMN use_mode text NOT NULL DEFAULT 'exploratory'
        CHECK (use_mode IN ('exploratory', 'publication'));
ALTER TABLE research_analysis_run
    ADD COLUMN use_mode text NOT NULL DEFAULT 'exploratory'
        CHECK (use_mode IN ('exploratory', 'publication'));

CREATE TABLE research_diagnostic_decision (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    run_id     uuid NOT NULL,
    decision   text NOT NULL
               CHECK (decision IN ('unreviewed', 'accepted', 'rejected')),
    note       text NOT NULL DEFAULT '',
    decided_by uuid,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_diagnostic_decision_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_diagnostic_decision_run_fk FOREIGN KEY (tenant_id, run_id)
        REFERENCES research_analysis_run (tenant_id, id),
    CONSTRAINT research_diagnostic_decision_decided_by_fk FOREIGN KEY (decided_by)
        REFERENCES app_user (id),
    CONSTRAINT research_diagnostic_decision_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_diagnostic_decision_run_idx
    ON research_diagnostic_decision (tenant_id, run_id, created_at DESC, id DESC);

ALTER TABLE research_diagnostic_decision ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_diagnostic_decision FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_diagnostic_decision FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_diagnostic_decision_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: a diagnostic decision is an append-only fact; a changed decision is a new row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'record the decision with research.analysis_decide; the latest row wins';
END;
$$;

CREATE TRIGGER research_diagnostic_decision_immutable
    BEFORE UPDATE OR DELETE ON research_diagnostic_decision
    FOR EACH ROW EXECUTE FUNCTION refuse_research_diagnostic_decision_rewrite();
