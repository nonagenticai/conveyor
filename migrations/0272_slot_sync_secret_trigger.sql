-- 0272_slot_sync_secret_trigger.sql — conveyor#3533 P2: credential changes re-sync the slot.
--
-- Expand only: one SECURITY DEFINER trigger function and one trigger on `secret`. Creating,
-- rotating or deleting a tenant secret named `<service>.token` for one of the six slot-synced
-- services (`embedding`, `reranker`, `llm_medium`, `ocr`, `vlm`, `asr`) enqueues one pending
-- `slot_sync_outbox` row for that tenant/service, so an admin token refresh outside
-- `service_endpoint.set` mirrors the new credential into strata. Any other secret name enqueues
-- nothing. The trigger function is owned by `conveyor_migrate` and writes through the
-- `slot_sync_enqueue_owner` policy installed by migration 0235.
--
-- Idempotent and forward only: `CREATE OR REPLACE FUNCTION` plus `DROP TRIGGER IF EXISTS`.
-- Never edited after this slice closes (CONTRACT §2).

CREATE OR REPLACE FUNCTION slot_sync_enqueue_secret() RETURNS trigger
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
DECLARE
    v_service text;
BEGIN
    IF TG_OP IN ('INSERT', 'UPDATE') THEN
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
            INSERT INTO slot_sync_outbox (tenant_id, service)
            VALUES (NEW.tenant_id, v_service)
            ON CONFLICT (tenant_id, service) WHERE status = 'pending'
            DO UPDATE SET updated_at = now();
        END IF;
    END IF;

    -- A rename away from a slot-synced name still re-syncs the old service.
    IF TG_OP = 'UPDATE' AND OLD.name IS DISTINCT FROM NEW.name THEN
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
            INSERT INTO slot_sync_outbox (tenant_id, service)
            VALUES (OLD.tenant_id, v_service)
            ON CONFLICT (tenant_id, service) WHERE status = 'pending'
            DO UPDATE SET updated_at = now();
        END IF;
    END IF;

    IF TG_OP = 'DELETE' THEN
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
            INSERT INTO slot_sync_outbox (tenant_id, service)
            VALUES (OLD.tenant_id, v_service)
            ON CONFLICT (tenant_id, service) WHERE status = 'pending'
            DO UPDATE SET updated_at = now();
        END IF;
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS secret_slot_sync ON secret;

CREATE TRIGGER secret_slot_sync
AFTER INSERT OR UPDATE OR DELETE ON secret
FOR EACH ROW EXECUTE FUNCTION slot_sync_enqueue_secret();
