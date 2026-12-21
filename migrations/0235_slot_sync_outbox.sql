-- 0235_slot_sync_outbox.sql — conveyor#3209 P2: the provider-slot sync outbox and last-pushed state.
--
-- Expand only: two new tenant-scoped tables (`slot_sync_outbox`, `slot_sync_state`) with FORCE
-- RLS, plus a trigger on `tenant_service_endpoint` that enqueues one pending update whenever a
-- slot-synced service row (`embedding`, `reranker`, `llm_medium`, `ocr`, `vlm`, `asr`) is saved,
-- cleared or deleted. The prior release neither reads nor writes any of these relations.
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE TABLE slot_sync_outbox (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    service     text NOT NULL,
    status      text NOT NULL DEFAULT 'pending'
                CHECK (status IN ('pending', 'succeeded', 'failed')),
    attempts    integer NOT NULL DEFAULT 0,
    last_error  text,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT slot_sync_outbox_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT slot_sync_outbox_service_shape
        CHECK (service IN ('embedding', 'reranker', 'llm_medium', 'ocr', 'vlm', 'asr'))
);

-- One pending update per (tenant, service): a second save before the drainer runs folds into it.
CREATE UNIQUE INDEX slot_sync_outbox_pending_idx
    ON slot_sync_outbox (tenant_id, service)
    WHERE status = 'pending';
CREATE INDEX slot_sync_outbox_tenant_idx
    ON slot_sync_outbox (tenant_id, created_at, id);

ALTER TABLE slot_sync_outbox ENABLE ROW LEVEL SECURITY;
ALTER TABLE slot_sync_outbox FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON slot_sync_outbox FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The enqueue trigger fires during tenant migrations/backfills too, where the session runs as
-- the schema owner with no tenant GUC set (`conveyor_migrate` is FORCE-RLS bound like everyone
-- else). This policy lets the SECURITY DEFINER trigger function, which is owned by
-- conveyor_migrate, enqueue the row derived from the endpoint row itself. It is scoped TO
-- conveyor_migrate, so the runtime role still has only `tenant_isolation` and cannot reach
-- another tenant's outbox.
CREATE POLICY slot_sync_enqueue_owner ON slot_sync_outbox FOR ALL TO conveyor_migrate
    USING (true)
    WITH CHECK (true);

CREATE TABLE slot_sync_state (
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    service          text NOT NULL,
    pushed_token_fpr text,
    pushed_base_url  text,
    pushed_dialect   text,
    pushed_model     text,
    pushed_at        timestamptz,
    PRIMARY KEY (tenant_id, service),
    CONSTRAINT slot_sync_state_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT slot_sync_state_service_shape
        CHECK (service IN ('embedding', 'reranker', 'llm_medium', 'ocr', 'vlm', 'asr'))
);

ALTER TABLE slot_sync_state ENABLE ROW LEVEL SECURITY;
ALTER TABLE slot_sync_state FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON slot_sync_state FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE FUNCTION slot_sync_enqueue_endpoint() RETURNS trigger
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

CREATE TRIGGER tenant_service_endpoint_slot_sync
AFTER INSERT OR UPDATE OR DELETE ON tenant_service_endpoint
FOR EACH ROW EXECUTE FUNCTION slot_sync_enqueue_endpoint();
