-- 0174_usage_event.sql — the usage ledger for non-model spend (conveyor#2443 P1).
--
-- One row per metered unit: a **tool call** or a **turn**. Model spend stays in `inference_call`
-- (migration 0024) and is priced there; writing a model call here would double-count it.
--
-- The row is written in the caller's transaction, so a rolled-back unit leaves no usage event.
-- `subject` is the unit's own stable id (`tool_call.id`, `conversation_turn.id`); the unique
-- constraint makes a replay a no-op (`ON CONFLICT DO NOTHING` in `store::usage::record_usage_tx`).
--
-- RLS is ENABLE + FORCE with the one `tenant_isolation` policy, exactly as §2.11's pair.

CREATE TABLE usage_event (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    kind       text NOT NULL CHECK (kind IN ('tool_call', 'turn')),
    -- the metered unit's id, as text so one ledger holds both unit kinds
    subject    text NOT NULL CHECK (subject <> ''),
    quantity   int  NOT NULL DEFAULT 1 CHECK (quantity >= 0),
    at         timestamptz NOT NULL DEFAULT now(),
    -- NULL = not yet sent to the billing shim; the drain sets this in its transaction
    drained_at timestamptz,
    CONSTRAINT usage_event_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    -- one row per unit: a replay cannot invoice twice
    CONSTRAINT usage_event_unit_key UNIQUE (tenant_id, kind, subject)
);

-- The drain's worklist: the tenant's un-drained rows in insertion order.
CREATE INDEX usage_event_undrained_idx ON usage_event (tenant_id, at, id)
    WHERE drained_at IS NULL;

ALTER TABLE usage_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE usage_event FORCE  ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON usage_event FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
