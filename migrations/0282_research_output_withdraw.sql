-- 0281_research_output_withdraw.sql — R20-D of the research capability (S4 of the session-8
-- source-delta register; PLAN.md § R20-D; tracking issue #3423): withdrawing and superseding a
-- published output, and the successor link.
--
-- A published output is immutable, but the world moves on: an erratum, a retraction or a
-- corrected analysis must be able to retire it honestly. Two new terminal states:
--
--   withdrawn   the published output is withdrawn (who and why recorded);
--   superseded  the published output is replaced by a successor row that links back through
--               `supersedes_id`.
--
-- The state moves only through the human `research.output_withdraw` / `research.output_supersede`
-- actions: the trigger below allows `published -> withdrawn | superseded` alone, freezes the
-- publication identity, and keeps `supersedes_id` write-once on a prepared/compiled successor.
--
-- Expand only: one dropped CHECK re-added wider, four nullable/defaulted columns, one index
-- and the replaced `guard_research_output` function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_output DROP CONSTRAINT research_output_status_check;
ALTER TABLE research_output
    ADD CONSTRAINT research_output_status_check
        CHECK (status IN ('prepared', 'compiled', 'published', 'withdrawn', 'superseded'));

ALTER TABLE research_output
    ADD COLUMN supersedes_id   uuid,
    ADD COLUMN withdrawn_by    uuid,
    ADD COLUMN withdrawn_at    timestamptz,
    ADD COLUMN withdraw_reason text NOT NULL DEFAULT '';

ALTER TABLE research_output
    ADD CONSTRAINT research_output_supersedes_fk FOREIGN KEY (tenant_id, supersedes_id)
        REFERENCES research_output (tenant_id, id),
    ADD CONSTRAINT research_output_supersedes_not_self
        CHECK (supersedes_id IS NULL OR supersedes_id <> id),
    ADD CONSTRAINT research_output_withdrawn_by_fk FOREIGN KEY (withdrawn_by)
        REFERENCES app_user (id),
    ADD CONSTRAINT research_output_withdrawal_check CHECK (
        (status IN ('withdrawn', 'superseded'))
            = (withdrawn_by IS NOT NULL AND withdrawn_at IS NOT NULL)
    ),
    ADD CONSTRAINT research_output_withdrawal_reason_check CHECK (
        status IN ('withdrawn', 'superseded') OR withdraw_reason = ''
    );

CREATE INDEX research_output_supersedes_idx
    ON research_output (tenant_id, supersedes_id)
    WHERE supersedes_id IS NOT NULL;

-- ── the output lifecycle: published -> withdrawn | superseded is the only new edge ───────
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
        NEW.template_content_hash, NEW.created_by, NEW.created_by_kind, NEW.created_at,
        NEW.publication_approval_id, NEW.published_by, NEW.published_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.project_id, OLD.protocol_version_id, OLD.corpus_version_id,
        OLD.claim_ids, OLD.observation_ids, OLD.analysis_run_ids, OLD.snapshot,
        OLD.snapshot_hash, OLD.template_name, OLD.template_profile_version_id,
        OLD.template_content_hash, OLD.created_by, OLD.created_by_kind, OLD.created_at,
        OLD.publication_approval_id, OLD.published_by, OLD.published_at)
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
