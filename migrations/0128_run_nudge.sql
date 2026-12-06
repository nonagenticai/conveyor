-- 0125_run_nudge.sql — the pause-inject-resume nudge (D78; conveyor#1259 P3;
-- docs/design/GEMBA-WALK-PRESENCE.md §4). Renumbered above main's 0123 portfolio hierarchy and
-- 0124 portfolio default at the lane merge.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- A nudge is **executor input, not a delivered conversation** (§4), so it lives in its own
-- `run_nudge` row and never in the `message` family. One row per `runs.nudge` call; the action
-- bounds the message to 2,000 characters and the CHECK here is the database's copy of the same
-- bound (`char_length`, so the count is characters — the unit the action reports). `status` moves
-- `pending` -> `injected` exactly once, at the executor's step boundary, and `injected_at` is the
-- instant; the CHECK keeps the two in step.
--
-- The executor reads the pending rows and the run status together at the top of its loop (one
-- store call), applies each message as a steering user turn, marks the row `injected`, and only
-- then takes the next model or tool call. The tenant-scoped read is `(tenant_id, run_id, status)`.
--
-- Every row is ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on
-- `app_current_tenant()` (the 0074/0119/0121/0122 pattern). `requested_by` is the acting
-- principal when it is a real actor; the engine's nil actor records NULL rather than fail a FK.

CREATE TABLE run_nudge (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    run_id       uuid NOT NULL,
    message      text NOT NULL
                 CHECK (btrim(message) <> '' AND char_length(message) <= 2000),
    requested_by uuid,
    status       text NOT NULL DEFAULT 'pending'
                 CHECK (status IN ('pending', 'injected')),
    created_at   timestamptz NOT NULL DEFAULT now(),
    injected_at  timestamptz,
    CONSTRAINT run_nudge_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT run_nudge_run_fk FOREIGN KEY (run_id)
        REFERENCES run (id) ON DELETE CASCADE,
    CONSTRAINT run_nudge_requested_by_fk FOREIGN KEY (requested_by)
        REFERENCES app_user (id) ON DELETE SET NULL,
    -- A row is `injected` iff it records the instant; a `pending` row carries none.
    CONSTRAINT run_nudge_injected
        CHECK ((status = 'injected') = (injected_at IS NOT NULL))
);

-- The executor's boundary read: this tenant's pending rows for this run, oldest first.
CREATE INDEX ix_run_nudge_pending ON run_nudge (tenant_id, run_id, status);

ALTER TABLE run_nudge ENABLE ROW LEVEL SECURITY;
ALTER TABLE run_nudge FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON run_nudge FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
