-- 0239_authoring_sources.sql — uploaded authoring sources (issue #3353 P1).
--
-- An authoring intake (0064) starts as a brief plus an untyped `sources` array. This adds the
-- typed artifact row for a file uploaded through `POST /api/authoring/intakes/{id}/sources`:
-- the bytes live in `document` (the one document writer, `create_from_bytes`), and
-- `authoring_artifact` records which document belongs to which intake, its filename/MIME/size,
-- its ingest state, the strata_ingest job id returned by `documents.ingest`, and the extracted
-- passages / topic keys the classifier reads.
--
-- States: `queued` (recorded, no ingest job), `ingesting` (a push is in flight), `ingested`
-- (a job id is recorded) and `failed` (the ingest was refused; `error` carries the refusal).
-- Audio/video uploads are recorded `queued` with no ingest job; document/image types hand off to
-- strata_ingest and land `ingested` with the returned job id.
--
-- Expand-only: one new table. Every table is tenant-scoped with `app_current_tenant()`,
-- FORCE RLS and a `tenant_isolation` policy, matching 0064.

CREATE TABLE authoring_artifact (
    id            uuid NOT NULL DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    intake_id     uuid NOT NULL,
    document_id   uuid NOT NULL,
    filename      text NOT NULL,
    mime          text NOT NULL,
    bytes         bigint NOT NULL CHECK (bytes >= 0),
    state         text NOT NULL DEFAULT 'queued'
                  CHECK (state IN ('queued', 'ingesting', 'ingested', 'failed')),
    ingest_job_id uuid,
    topic_keys    jsonb NOT NULL DEFAULT '[]'::jsonb,
    passages      jsonb NOT NULL DEFAULT '[]'::jsonb,
    error         text,
    version       bigint NOT NULL DEFAULT 1,
    created_by    uuid,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT authoring_artifact_pkey PRIMARY KEY (tenant_id, id),
    CONSTRAINT authoring_artifact_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT authoring_artifact_intake_fk FOREIGN KEY (intake_id)
        REFERENCES authoring_intake (id) ON DELETE CASCADE,
    CONSTRAINT authoring_artifact_document_fk FOREIGN KEY (document_id)
        REFERENCES document (id) ON DELETE CASCADE,
    CONSTRAINT authoring_artifact_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id) ON DELETE SET NULL,
    CONSTRAINT authoring_artifact_filename_not_blank CHECK (btrim(filename) <> ''),
    CONSTRAINT authoring_artifact_mime_not_blank CHECK (btrim(mime) <> ''),
    CONSTRAINT authoring_artifact_topic_keys_is_array
        CHECK (jsonb_typeof(topic_keys) = 'array'),
    CONSTRAINT authoring_artifact_passages_is_array
        CHECK (jsonb_typeof(passages) = 'array'),
    CONSTRAINT authoring_artifact_failed_has_error
        CHECK (state <> 'failed' OR (error IS NOT NULL AND btrim(error) <> ''))
);
CREATE INDEX authoring_artifact_intake_idx
    ON authoring_artifact (tenant_id, intake_id, created_at ASC, id ASC);
CREATE INDEX authoring_artifact_document_idx
    ON authoring_artifact (tenant_id, document_id);

ALTER TABLE authoring_artifact ENABLE ROW LEVEL SECURITY;
ALTER TABLE authoring_artifact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON authoring_artifact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
