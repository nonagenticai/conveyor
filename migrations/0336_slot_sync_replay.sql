-- 0335_slot_sync_replay.sql — conveyor#3772: operator list/replay of failed slot_sync_outbox rows.
--
-- Expand only: adds replay attribution (`replayed_at`, `replayed_by`), the fold link
-- (`folded_into`), the separated `skip_reason` column, an append-only attempt/replay history
-- table, a partial index for `status = 'failed'`, widens the status CHECK so a folded source row
-- has its own state (`folded`), and replaces the two enqueue trigger functions so enqueue and
-- replay serialise on the same per-`(tenant, service)` advisory lock. The prior release neither
-- reads nor writes the new columns or table; every added column is nullable, the status CHECK
-- only widens, and the old INSERT/UPDATE shapes remain valid.
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE slot_sync_outbox
    DROP CONSTRAINT IF EXISTS slot_sync_outbox_status_check;

ALTER TABLE slot_sync_outbox
    ADD CONSTRAINT slot_sync_outbox_status_check
        CHECK (status IN ('pending', 'succeeded', 'failed', 'folded'));

ALTER TABLE slot_sync_outbox
    ADD COLUMN skip_reason text,
    ADD COLUMN replayed_at timestamptz,
    ADD COLUMN replayed_by uuid,
    ADD COLUMN folded_into uuid;

ALTER TABLE slot_sync_outbox
    ADD CONSTRAINT slot_sync_outbox_folded_into_fk
        FOREIGN KEY (folded_into) REFERENCES slot_sync_outbox (id) ON DELETE SET NULL;

-- Failures beyond one page are discoverable and countable through this partial index.
CREATE INDEX slot_sync_outbox_failed_idx
    ON slot_sync_outbox (tenant_id, created_at, id)
    WHERE status = 'failed';

-- Append-only attempt/replay history: one row per drainer attempt and per operator replay or
-- fold. `epoch` is the attempt ordinal for an `attempt` row and the per-row replay ordinal for a
-- `replay` or `fold` row; `attempts` snapshots the row's attempt count at the event.
CREATE TABLE slot_sync_outbox_history (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    outbox_id   uuid NOT NULL,
    kind        text NOT NULL CHECK (kind IN ('attempt', 'replay', 'fold')),
    epoch       integer NOT NULL CHECK (epoch >= 1),
    attempts    integer NOT NULL CHECK (attempts >= 0),
    actor_id    uuid,
    detail      text,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT slot_sync_outbox_history_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT slot_sync_outbox_history_outbox_fk
        FOREIGN KEY (outbox_id) REFERENCES slot_sync_outbox (id) ON DELETE CASCADE
);

CREATE INDEX slot_sync_outbox_history_outbox_idx
    ON slot_sync_outbox_history (tenant_id, outbox_id, created_at, id);

ALTER TABLE slot_sync_outbox_history ENABLE ROW LEVEL SECURITY;
ALTER TABLE slot_sync_outbox_history FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON slot_sync_outbox_history FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- Replay and enqueue share one advisory lock keyed on (tenant, service), so a concurrent save
-- (endpoint edit or token rotation) and a replay (or two replays) cannot both observe a stale
-- state and race the pending-row unique index.
CREATE OR REPLACE FUNCTION slot_sync_enqueue_endpoint() RETURNS trigger
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
DECLARE
    v_tenant  uuid;
    v_service text;
BEGIN
    IF TG_OP = 'DELETE' THEN
        v_tenant := OLD.tenant_id;
        v_service := OLD.service;
    ELSE
        v_tenant := NEW.tenant_id;
        v_service := NEW.service;
    END IF;
    IF v_service IN ('embedding', 'reranker', 'llm_medium', 'ocr', 'vlm', 'asr') THEN
        PERFORM pg_advisory_xact_lock(
            hashtextextended('conveyor_slot_sync_row:' || v_tenant::text || ':' || v_service, 0)
        );
        INSERT INTO slot_sync_outbox (tenant_id, service)
        VALUES (v_tenant, v_service)
        ON CONFLICT (tenant_id, service) WHERE status = 'pending'
        DO UPDATE SET updated_at = now();
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;

CREATE OR REPLACE FUNCTION slot_sync_enqueue_secret() RETURNS trigger
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
DECLARE
    v_tenant  uuid;
    v_service text;
BEGIN
    IF TG_OP IN ('INSERT', 'UPDATE') THEN
        v_tenant := NEW.tenant_id;
        v_service := CASE NEW.name
            WHEN 'embedding.token' THEN 'embedding'
            WHEN 'reranker.token' THEN 'reranker'
            WHEN 'llm_medium.token' THEN 'llm_medium'
            WHEN 'ocr.token' THEN 'ocr'
            WHEN 'vlm.token' THEN 'vlm'
            WHEN 'asr.token' THEN 'asr'
            ELSE NULL
        END;
        IF v_service IS NOT NULL THEN
            PERFORM pg_advisory_xact_lock(
                hashtextextended(
                    'conveyor_slot_sync_row:' || v_tenant::text || ':' || v_service, 0
                )
            );
            INSERT INTO slot_sync_outbox (tenant_id, service)
            VALUES (v_tenant, v_service)
            ON CONFLICT (tenant_id, service) WHERE status = 'pending'
            DO UPDATE SET updated_at = now();
        END IF;
    END IF;

    -- A rename away from a slot-synced name still re-syncs the old service.
    IF TG_OP = 'UPDATE' AND OLD.name IS DISTINCT FROM NEW.name THEN
        v_tenant := OLD.tenant_id;
        v_service := CASE OLD.name
            WHEN 'embedding.token' THEN 'embedding'
            WHEN 'reranker.token' THEN 'reranker'
            WHEN 'llm_medium.token' THEN 'llm_medium'
            WHEN 'ocr.token' THEN 'ocr'
            WHEN 'vlm.token' THEN 'vlm'
            WHEN 'asr.token' THEN 'asr'
            ELSE NULL
        END;
        IF v_service IS NOT NULL THEN
            PERFORM pg_advisory_xact_lock(
                hashtextextended(
                    'conveyor_slot_sync_row:' || v_tenant::text || ':' || v_service, 0
                )
            );
            INSERT INTO slot_sync_outbox (tenant_id, service)
            VALUES (v_tenant, v_service)
            ON CONFLICT (tenant_id, service) WHERE status = 'pending'
            DO UPDATE SET updated_at = now();
        END IF;
    END IF;

    IF TG_OP = 'DELETE' THEN
        v_tenant := OLD.tenant_id;
        v_service := CASE OLD.name
            WHEN 'embedding.token' THEN 'embedding'
            WHEN 'reranker.token' THEN 'reranker'
            WHEN 'llm_medium.token' THEN 'llm_medium'
            WHEN 'ocr.token' THEN 'ocr'
            WHEN 'vlm.token' THEN 'vlm'
            WHEN 'asr.token' THEN 'asr'
            ELSE NULL
        END;
        IF v_service IS NOT NULL THEN
            PERFORM pg_advisory_xact_lock(
                hashtextextended(
                    'conveyor_slot_sync_row:' || v_tenant::text || ':' || v_service, 0
                )
            );
            INSERT INTO slot_sync_outbox (tenant_id, service)
            VALUES (v_tenant, v_service)
            ON CONFLICT (tenant_id, service) WHERE status = 'pending'
            DO UPDATE SET updated_at = now();
        END IF;
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;
