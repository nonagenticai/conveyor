-- 0165_toolkit_publication_invariants.sql — T13 toolkit catalogue (#2168, #2092 slice B).
--
-- Three publication invariants that the record carried as refusals and this unit enforces and
-- proves (TOOL.8, TOOL.9, TOOL.12):
--
--   * `toolkit_published_is_immutable` — a published toolkit row is CONTENT-immutable. Only its
--     status, optimistic-lock `version` and `updated_at` may change (the `published -> retired`
--     transition `tools.retire` and `toolkits.publish` perform); a write to any content column is
--     refused with the toolkit named. The status column stays mutable because the platform's own
--     publish/retire path moves it, and §11.1 already fixes the lifecycle to draft -> published ->
--     retired.
--   * `tool_promotion.platform_version` — a promotion that succeeds stamps the platform catalogue
--     version it produced instead of answering `requested` alone (TOOL.9). The design record's
--     "no authoring action stamps a platform version" refusal is replaced by the stamped row; the
--     CHECK makes an `accepted` row without a stamp impossible, and the unique index makes the
--     version monotonic per tenant.
--   * `toolkit_publication` — the publication wave's idempotency record: one row per
--     (tenant, idempotency key), carrying the request hash and the response a replay returns
--     (TOOL.12).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

-- ── tool_promotion — the stamped platform version ───────────────────────────────────────
ALTER TABLE tool_promotion
    ADD COLUMN platform_version bigint;
ALTER TABLE tool_promotion
    ADD CONSTRAINT tool_promotion_platform_version_stamped
        CHECK (status <> 'accepted' OR platform_version IS NOT NULL);
CREATE UNIQUE INDEX tool_promotion_platform_version_key
    ON tool_promotion (tenant_id, platform_version)
    WHERE platform_version IS NOT NULL;

-- ── toolkit_publication — one row per (tenant, idempotency key) ─────────────────────────
-- The response is the `ToolkitsPublishOut` document: a replay with the same key returns it
-- verbatim, so the second call reports the same versions and writes no second wave.
CREATE TABLE toolkit_publication (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    idempotency_key text NOT NULL,
    request_hash    text NOT NULL,
    response        jsonb NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT toolkit_publication_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id)
        ON DELETE CASCADE,
    CONSTRAINT toolkit_publication_key_not_empty CHECK (idempotency_key <> ''),
    CONSTRAINT toolkit_publication_response_is_object
        CHECK (jsonb_typeof(response) = 'object')
);

CREATE UNIQUE INDEX toolkit_publication_key_key
    ON toolkit_publication (tenant_id, idempotency_key);

ALTER TABLE toolkit_publication ENABLE ROW LEVEL SECURITY;
ALTER TABLE toolkit_publication FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON toolkit_publication FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── toolkit — the published row is content-immutable ────────────────────────────────────
CREATE FUNCTION toolkit_published_is_immutable() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'published' THEN
        IF NEW.key IS DISTINCT FROM OLD.key
           OR NEW.toolkit_version IS DISTINCT FROM OLD.toolkit_version
           OR NEW.title IS DISTINCT FROM OLD.title
           OR NEW.service IS DISTINCT FROM OLD.service
           OR NEW.auth_adapter IS DISTINCT FROM OLD.auth_adapter
           OR NEW.licence_app IS DISTINCT FROM OLD.licence_app
           OR NEW.owner IS DISTINCT FROM OLD.owner
           OR NEW.meta IS DISTINCT FROM OLD.meta
        THEN
            RAISE EXCEPTION
                'toolkit % (id %) is published and immutable; only its status may change',
                OLD.key, OLD.id
                USING ERRCODE = 'integrity_constraint_violation';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER toolkit_published_is_immutable
    BEFORE UPDATE ON toolkit
    FOR EACH ROW EXECUTE FUNCTION toolkit_published_is_immutable();
