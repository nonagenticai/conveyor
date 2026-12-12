-- 0173_run_step_gate.sql — conveyor#2359 P4: the per-step fail-closed gate's verdict evidence.
--
-- The agent loop asks a tenant's external gate once before every step (see
-- crates/actions/src/workflow/agent.rs and the `run.gate` action). This table is the verdict the
-- gate returned for one ask: the evidence an operator reads when a step deferred or failed
-- closed. It is written by `run.gate` after the gate answered and never by anything that decides
-- an approval — the gate only READS approvals; destructive authorisation stays
-- `require_approval_tx`.
--
-- Opt-in is per tenant (`tenant.settings -> 'run_gate' -> 'enabled'`). A tenant that never opts in
-- asks the action and gets `allow` with no row written, so the table holds only the asks of a
-- tenant that chose to gate its runs.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE TABLE run_step_gate (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    run_id      uuid NOT NULL,
    run_step_id uuid,
    -- The step/turn ordinal the loop was about to take when it asked (1-based).
    position    int NOT NULL CHECK (position >= 1),
    verdict     text NOT NULL CHECK (verdict IN ('allow', 'pending', 'deny')),
    reason      text,
    -- The gate destination that answered, for the operator's diagnosis.
    gate_ref    text,
    latency_ms  int CHECK (latency_ms IS NULL OR latency_ms >= 0),
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT run_step_gate_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT run_step_gate_run_fk FOREIGN KEY (run_id)
        REFERENCES run (id) ON DELETE CASCADE
);

-- A run's verdicts in ask order: the read an operator or a sweep makes.
CREATE INDEX ix_run_step_gate_run ON run_step_gate (tenant_id, run_id, created_at);

ALTER TABLE run_step_gate ENABLE ROW LEVEL SECURITY;
ALTER TABLE run_step_gate FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON run_step_gate FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
