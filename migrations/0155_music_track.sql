-- 0155_music_track.sql — conveyor#1820 U2: the tenant music library and the run's audio bed
-- (docs/plans/08-W2V-GAP-REGISTER.md U2, `docs/plans/w2v-gap/issues/U2-music-library.md` P1–P2).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- `music_track` is a stored audio document plus the tenant's **recorded human claim** that its
-- use is rights-cleared. The platform cannot verify a right (the gap register's R2), so it
-- stores the attestation text and who made it; a later verifier reads the claim, never a verdict.
--
-- `music_attachment` binds exactly one track to one run — `UNIQUE (run_id)` is the invariant
-- (re-attaching REPLACES the bed; there is no second row to disagree with). The attestation is
-- snapshotted at attach time so the compile read carries the claim that authorised this bed even
-- if the library row changes later. Rights verification is out of scope here.
--
-- Both tables carry `tenant_id` and FORCE RLS with the same `tenant_isolation` policy: a run and
-- a track can only meet inside one tenant, and a joined compile read cannot cross tenants.

CREATE TABLE music_track (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    document_id uuid NOT NULL,
    title       text NOT NULL,
    attestation text NOT NULL,
    created_by  uuid NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT music_track_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT music_track_attestation_not_blank CHECK (btrim(attestation) <> ''),
    CONSTRAINT music_track_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT music_track_document_fk FOREIGN KEY (document_id)
        REFERENCES document (id) ON DELETE RESTRICT,
    CONSTRAINT music_track_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id) ON DELETE RESTRICT
);

-- The library read: newest first, id breaks ties inside one instant.
CREATE INDEX ix_music_track_created ON music_track (tenant_id, created_at DESC, id);

CREATE TABLE music_attachment (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    run_id      uuid NOT NULL,
    track_id    uuid NOT NULL,
    attestation text NOT NULL,
    attached_by uuid NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    -- One bed per run: a re-attach upserts this row instead of adding a second.
    CONSTRAINT music_attachment_run_key UNIQUE (run_id),
    CONSTRAINT music_attachment_attestation_not_blank CHECK (btrim(attestation) <> ''),
    CONSTRAINT music_attachment_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT music_attachment_run_fk FOREIGN KEY (run_id)
        REFERENCES run (id) ON DELETE CASCADE,
    CONSTRAINT music_attachment_track_fk FOREIGN KEY (track_id)
        REFERENCES music_track (id) ON DELETE RESTRICT,
    CONSTRAINT music_attachment_attached_by_fk FOREIGN KEY (attached_by)
        REFERENCES app_user (id) ON DELETE RESTRICT
);

ALTER TABLE music_track ENABLE ROW LEVEL SECURITY;
ALTER TABLE music_track FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON music_track FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE music_attachment ENABLE ROW LEVEL SECURITY;
ALTER TABLE music_attachment FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON music_attachment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
