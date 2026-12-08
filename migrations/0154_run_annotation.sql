-- #1822 U4 — timecoded annotations on run stages.
--
-- One row per annotation on a `run_step` (a run stage), carrying its author, body, an optional
-- timecode in milliseconds and the open -> applied | dismissed lifecycle. The action validates
-- the timecode against the run's own successful media.probe_video result; this table enforces
-- only non-negativity and the state/field agreement, so a row can never claim a terminal state
-- without the field that state requires.

CREATE TABLE run_annotation (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    run_id         uuid NOT NULL,
    run_step_id    uuid NOT NULL,
    author_id      uuid NOT NULL,
    body           text NOT NULL,
    timecode_ms    bigint,
    state          text NOT NULL DEFAULT 'open'
                   CHECK (state IN ('open', 'applied', 'dismissed')),
    resolution_ref text,
    dismiss_reason text,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    version        bigint NOT NULL DEFAULT 1,
    CONSTRAINT run_annotation_run_fk FOREIGN KEY (run_id) REFERENCES run (id),
    CONSTRAINT run_annotation_run_step_fk FOREIGN KEY (run_step_id) REFERENCES run_step (id),
    CONSTRAINT run_annotation_body_not_blank CHECK (btrim(body) <> ''),
    CONSTRAINT run_annotation_timecode_non_negative
        CHECK (timecode_ms IS NULL OR timecode_ms >= 0),
    CONSTRAINT run_annotation_state_fields CHECK (
        (state = 'open' AND resolution_ref IS NULL AND dismiss_reason IS NULL)
        OR (state = 'applied' AND resolution_ref IS NOT NULL AND dismiss_reason IS NULL)
        OR (state = 'dismissed' AND dismiss_reason IS NOT NULL AND resolution_ref IS NULL)
    )
);
CREATE INDEX run_annotation_step_idx
    ON run_annotation (tenant_id, run_step_id, created_at, id);
CREATE INDEX run_annotation_run_idx
    ON run_annotation (tenant_id, run_id, created_at, id);

-- ENABLE + FORCE, one FOR ALL policy with USING and WITH CHECK each (the estate RLS pattern).
ALTER TABLE run_annotation ENABLE ROW LEVEL SECURITY;
ALTER TABLE run_annotation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON run_annotation FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
