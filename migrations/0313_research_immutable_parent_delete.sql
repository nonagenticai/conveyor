-- 0273_research_immutable_parent_delete.sql — research capability hardening: deleting a
-- research profile, protocol or corpus identity cascades ON DELETE CASCADE to its version rows,
-- which are immutable history (0247/0248). A runtime bug must not be able to erase a pinned
-- definition through its parent.
--
-- `scripts/grants-runtime.sql` withdraws DELETE from the runtime role on the three parent
-- identities; these BEFORE DELETE triggers refuse the cascade at the database too, for every
-- role (including a superuser delete). `CREATE OR REPLACE FUNCTION` + `DROP TRIGGER IF EXISTS`
-- + `CREATE TRIGGER` keep the migration replay-safe.
--
-- Expand-only: one trigger function and three triggers; no table or column change. Forward
-- only: never edit after this slice closes (CONTRACT §2).

CREATE OR REPLACE FUNCTION refuse_research_version_delete() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the version row is immutable history; a correction is a new version',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'insert a new version instead of deleting an immutable research version row';
END;
$$;

DROP TRIGGER IF EXISTS research_profile_version_delete_immutable
    ON research_profile_version;
CREATE TRIGGER research_profile_version_delete_immutable
    BEFORE DELETE ON research_profile_version
    FOR EACH ROW EXECUTE FUNCTION refuse_research_version_delete();

DROP TRIGGER IF EXISTS research_protocol_version_delete_immutable
    ON research_protocol_version;
CREATE TRIGGER research_protocol_version_delete_immutable
    BEFORE DELETE ON research_protocol_version
    FOR EACH ROW EXECUTE FUNCTION refuse_research_version_delete();

DROP TRIGGER IF EXISTS research_corpus_version_delete_immutable
    ON research_corpus_version;
CREATE TRIGGER research_corpus_version_delete_immutable
    BEFORE DELETE ON research_corpus_version
    FOR EACH ROW EXECUTE FUNCTION refuse_research_version_delete();
