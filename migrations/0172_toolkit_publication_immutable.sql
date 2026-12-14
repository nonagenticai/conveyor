-- 0171_toolkit_publication_immutable.sql — a published toolkit version is immutable
-- (SPEC_V2 §11.8; conveyor#2092 TOOL.8, T13 rework).
--
-- `crates/store/src/tool.rs` states the invariant: a published toolkit version is an immutable
-- row set — `toolkit` plus its `tool` rows. A change in the manifest's content inserts the next
-- `toolkit_version`; it never updates a published row. The only in-place transition is `status`
-- (draft → published → retired), which is what makes a draft unbound and a retirement safe.
--
-- This migration makes the database uphold the row half of that invariant: while `status =
-- 'published'`, the columns that define what was published — the identity (`key`,
-- `toolkit_version`), the destination (`service`), the auth adapter, the licence app, the title,
-- the owner and the tenant — cannot be rewritten. `status`, `meta`, `version` (the optimistic
-- lock) and `updated_at` stay writable: the lifecycle moves status, the lock bumps, and a
-- content change is a new row, never an edit.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE FUNCTION refuse_published_toolkit_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'published'
       AND (NEW.tenant_id, NEW.key, NEW.toolkit_version, NEW.title, NEW.service,
            NEW.auth_adapter, NEW.licence_app, NEW.owner)
           IS DISTINCT FROM
           (OLD.tenant_id, OLD.key, OLD.toolkit_version, OLD.title, OLD.service,
            OLD.auth_adapter, OLD.licence_app, OLD.owner)
    THEN
        RAISE EXCEPTION
            'toolkit %@% is published and immutable: change the manifest and publish a new toolkit_version',
            OLD.key, OLD.toolkit_version
            USING ERRCODE = '23514',
                  HINT = 'a published toolkit version is a new row, never an edit';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER toolkit_published_immutable
    BEFORE UPDATE ON toolkit
    FOR EACH ROW
    EXECUTE FUNCTION refuse_published_toolkit_rewrite();
