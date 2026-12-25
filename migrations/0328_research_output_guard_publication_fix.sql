-- 0291_research_output_guard_publication_fix.sql — session-12 deep-validation fix for the
-- research capability (PLAN.md § R20-D; tracking issue #3423): the 0281 `guard_research_output`
-- rewrite put `publication_approval_id`, `published_by` and `published_at` inside the
-- immutable snapshot tuple, so a `compiled -> published` transition (which records exactly
-- those three fields) was refused with "snapshot and template are immutable".
--
-- Restores the 0252 tuple (snapshot and template only) and freezes the publication fields on
-- their own edge: they move only on the `compiled -> published` transition.
--
-- Forward only: replaces the trigger function; no table or data change.

CREATE OR REPLACE FUNCTION guard_research_output() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'research output % cannot be deleted: the row is a pinned snapshot',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF (NEW.tenant_id, NEW.project_id, NEW.protocol_version_id, NEW.corpus_version_id,
        NEW.claim_ids, NEW.observation_ids, NEW.analysis_run_ids, NEW.snapshot,
        NEW.snapshot_hash, NEW.template_name, NEW.template_profile_version_id,
        NEW.template_content_hash, NEW.created_by, NEW.created_by_kind, NEW.created_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.project_id, OLD.protocol_version_id, OLD.corpus_version_id,
        OLD.claim_ids, OLD.observation_ids, OLD.analysis_run_ids, OLD.snapshot,
        OLD.snapshot_hash, OLD.template_name, OLD.template_profile_version_id,
        OLD.template_content_hash, OLD.created_by, OLD.created_by_kind, OLD.created_at)
    THEN
        RAISE EXCEPTION 'research output % snapshot and template are immutable', OLD.id
            USING ERRCODE = '23514',
                  HINT = 'a changed snapshot is a new output row';
    END IF;
    IF OLD.supersedes_id IS NOT NULL
       AND NEW.supersedes_id IS DISTINCT FROM OLD.supersedes_id
    THEN
        RAISE EXCEPTION 'research output % supersedes_id is immutable once set', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.supersedes_id IS NULL
       AND NEW.supersedes_id IS NOT NULL
       AND OLD.status NOT IN ('prepared', 'compiled')
    THEN
        RAISE EXCEPTION 'research output % can link a superseded output only before publication',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status IN ('withdrawn', 'superseded') THEN
        RAISE EXCEPTION 'research output % is % and immutable', OLD.id, OLD.status
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status = 'published' AND NEW.status = 'published' THEN
        RAISE EXCEPTION 'research output % is published and immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF NOT (
        (OLD.status = 'prepared' AND NEW.status IN ('prepared', 'compiled'))
        OR (OLD.status = 'compiled' AND NEW.status IN ('compiled', 'published'))
        OR (OLD.status = 'published' AND NEW.status IN ('published', 'withdrawn', 'superseded'))
    ) THEN
        RAISE EXCEPTION 'research output % cannot move from % to %', OLD.id, OLD.status, NEW.status
            USING ERRCODE = '23514',
                  HINT = 'prepared -> compiled -> published -> withdrawn | superseded';
    END IF;
    IF (NEW.publication_approval_id, NEW.published_by, NEW.published_at)
           IS DISTINCT FROM (OLD.publication_approval_id, OLD.published_by, OLD.published_at)
       AND NOT (OLD.status = 'compiled' AND NEW.status = 'published')
    THEN
        RAISE EXCEPTION 'research output % publication fields move only on publication', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status <> 'prepared'
       AND (NEW.documents, NEW.artifact_hash, NEW.manifest, NEW.manifest_hash,
            NEW.governed_asset_id)
           IS DISTINCT FROM
           (OLD.documents, OLD.artifact_hash, OLD.manifest, OLD.manifest_hash,
            OLD.governed_asset_id)
    THEN
        RAISE EXCEPTION 'research output % compiled fields are frozen', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status = 'prepared' AND NEW.status = 'prepared'
       AND (NEW.publication_approval_id IS NOT NULL
            OR NEW.published_by IS NOT NULL
            OR NEW.published_at IS NOT NULL)
    THEN
        RAISE EXCEPTION 'research output % cannot record publication fields before compiling',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF (NEW.withdrawn_by, NEW.withdrawn_at, NEW.withdraw_reason)
           IS DISTINCT FROM (OLD.withdrawn_by, OLD.withdrawn_at, OLD.withdraw_reason)
       AND NOT (OLD.status = 'published' AND NEW.status IN ('withdrawn', 'superseded'))
    THEN
        RAISE EXCEPTION 'research output % withdrawal fields move only through withdraw or supersede',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;
