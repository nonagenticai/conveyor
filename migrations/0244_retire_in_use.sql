-- 0244_retire_in_use.sql — #3356 P2 (MECH.2.1, MECH.2.2): retire/archive with in-use checks,
-- a terminal archived state and transactional secret teardown.
--
-- Expand-only:
--   * `authoring_asset.status` gains one value (`archived`) in a wider CHECK: every previously
--     legal status stays legal. `meta` (default `{}`) records the retirement facts and
--     `archived_at` is the timestamp the row was archived.
--   * `authoring_asset_secret` links an authoring asset to the `secret` rows it owns (the
--     stored source secrets). The retirement transaction deletes the linked secrets and their
--     link rows in the same transaction; `secret.scope` is also set to
--     `authoring_asset:<id>` so a name-based teardown is possible without the link table.
--   * A BEFORE UPDATE trigger makes `archived` terminal at the database: no update may rewrite
--     an archived row (the store refuses first with a typed 409 `invalid_state`).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE authoring_asset DROP CONSTRAINT IF EXISTS authoring_asset_status_check;

ALTER TABLE authoring_asset
    ADD CONSTRAINT authoring_asset_status_check
    CHECK (status IN ('draft', 'reviewed', 'rejected', 'published', 'archived'));

ALTER TABLE authoring_asset
    ADD COLUMN meta jsonb NOT NULL DEFAULT '{}'::jsonb,
    ADD COLUMN archived_at timestamptz;

ALTER TABLE authoring_asset
    ADD CONSTRAINT authoring_asset_meta_is_object
    CHECK (jsonb_typeof(meta) = 'object');

-- The terminal guard: an archived asset is history. No UPDATE — review, publish, a second
-- retire, or a hand-written edit — may move it again.
CREATE FUNCTION refuse_archived_authoring_asset_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'archived' THEN
        RAISE EXCEPTION
            'invalid_state: authoring asset % is archived; retirement is terminal',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER authoring_asset_archived_terminal
    BEFORE UPDATE ON authoring_asset
    FOR EACH ROW
    EXECUTE FUNCTION refuse_archived_authoring_asset_rewrite();

-- ── authoring_asset_secret — the source secrets an authoring asset owns ──────────────────
-- The link is the concrete teardown relation: retiring the asset deletes every `secret` row
-- reachable from this table (and from `secret.scope = 'authoring_asset:<id>'`) inside the
-- retirement transaction. The secret FK cascades the link when the secret is deleted.
CREATE TABLE authoring_asset_secret (
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    asset_id   uuid NOT NULL,
    secret_id  uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT authoring_asset_secret_pkey PRIMARY KEY (asset_id, secret_id),
    CONSTRAINT authoring_asset_secret_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT authoring_asset_secret_asset_fk FOREIGN KEY (asset_id)
        REFERENCES authoring_asset (id) ON DELETE CASCADE,
    CONSTRAINT authoring_asset_secret_secret_fk FOREIGN KEY (secret_id)
        REFERENCES secret (id) ON DELETE CASCADE
);
CREATE INDEX authoring_asset_secret_tenant_idx
    ON authoring_asset_secret (tenant_id, asset_id);

ALTER TABLE authoring_asset_secret ENABLE ROW LEVEL SECURITY;
ALTER TABLE authoring_asset_secret FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON authoring_asset_secret FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
