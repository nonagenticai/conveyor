-- 0181_conversation_external.sql — conversations submitted by an external front end
-- (the agent platform's website assistant; owner plan U3, conveyor#2568).
--
-- Additive/expand only (migrations/README.md): the existing copilot rows keep NULL
-- `external_id`, `channel = 'copilot'` and `meta = '{}'`. A conversation delivered by an
-- external source is addressed by `(tenant_id, external_id)`; the partial unique index makes
-- the upsert idempotent while leaving the existing copilot rows (NULL external_id) unconstrained.
-- `channel`, `external_customer_ref` and `meta` carry the source and customer context the
-- transcript arrived with. Both tables keep the 0018 `tenant_isolation` ROW LEVEL SECURITY
-- policy (ENABLE + FORCE): the new columns inherit it.
ALTER TABLE conversation
    ADD COLUMN external_id           text,
    ADD COLUMN channel               text NOT NULL DEFAULT 'copilot',
    ADD COLUMN external_customer_ref text,
    ADD COLUMN meta                  jsonb NOT NULL DEFAULT '{}'::jsonb;

ALTER TABLE conversation
    ADD CONSTRAINT conversation_external_id_not_blank
        CHECK (external_id IS NULL OR btrim(external_id) <> ''),
    ADD CONSTRAINT conversation_channel_not_blank
        CHECK (btrim(channel) <> '');

CREATE UNIQUE INDEX conversation_tenant_external_id_key
    ON conversation (tenant_id, external_id)
    WHERE external_id IS NOT NULL;
