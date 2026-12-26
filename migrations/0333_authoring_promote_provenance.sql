-- 0333_authoring_promote_provenance.sql — provenance and claim/lease columns for queued-media
-- promotion (conveyor#3771 P8).
--
-- An `authoring_artifact` row promoted through `authoring.promote_source` records who promoted
-- it (`promoted_by`) and when (`promoted_at`). The status-guarded claim on the promotion path
-- stamps `claimed_at` and a short lease `claim_expires_at` so a crashed promote is visible as a
-- stale `ingesting` row and can be reconciled from `document.external_ref`.
--
-- Expand-only: four nullable columns on an existing table, plus one nullable FK. Old rows carry
-- NULLs, and the prior release neither reads nor writes them.

ALTER TABLE authoring_artifact
    ADD COLUMN promoted_by uuid,
    ADD COLUMN promoted_at timestamptz,
    ADD COLUMN claimed_at timestamptz,
    ADD COLUMN claim_expires_at timestamptz;

ALTER TABLE authoring_artifact
    ADD CONSTRAINT authoring_artifact_promoted_by_fk FOREIGN KEY (promoted_by)
        REFERENCES app_user (id) ON DELETE SET NULL;
