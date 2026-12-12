-- conveyor#1992 (W2V gap U6): app-review capture and scoring.
--
-- Two rows make one review. `app_capture` binds one store document — a screenshot or a screen
-- recording — to the app it came from (`document_id` is the store's document row; it carries no
-- FK, exactly like `review_item.run_id`, because the document family already anchors its own
-- tenancy). `app_review` is the analysis run over that capture: it starts `running` and completes
-- exactly once with the report's `scores` and `findings`, which is why the completion path is a
-- status CAS (`WHERE status = 'running'`) in `crates/store/src/app_review.rs`, not an upsert.
--
-- The media type is constrained HERE as well as validated in the store: this flow only ever
-- inspects a still image or a recording, and a direct INSERT must not be able to attach a PDF and
-- leave the analysis actions guessing.
--
-- Every row is ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on `app_current_tenant()`
-- (the 0128/0054 pattern). The store's reads and writes also carry an explicit `tenant_id` — RLS
-- is the backstop, not the only filter.
--
-- Both tables are ordinary mutable evidence rows: a review completes by a status CAS, so the
-- runtime role needs UPDATE. The schema-wide GRANT in `scripts/grants-runtime.sql` already
-- covers them and nothing there revokes them; do NOT add a per-table GRANT to that file — it is
-- re-applied against a partial (fresh_at) schema where this migration has not run.
CREATE TABLE app_capture (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    app_identifier text NOT NULL,
    document_id    uuid NOT NULL,
    media_type     text NOT NULL,
    created_by     text NOT NULL DEFAULT '',
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    version        int NOT NULL DEFAULT 1,
    CONSTRAINT app_capture_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    -- An app identifier is the capture's subject; a blank one names nothing.
    CONSTRAINT app_capture_app_identifier_not_blank CHECK (btrim(app_identifier) <> ''),
    CONSTRAINT app_capture_media_type CHECK (
        media_type LIKE 'image/%' OR media_type LIKE 'video/%'
    )
);

-- The capture list: this tenant's captures, grouped by app.
CREATE INDEX app_capture_tenant_app
    ON app_capture (tenant_id, app_identifier);

CREATE TABLE app_review (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    capture_id  uuid NOT NULL,
    status      text NOT NULL DEFAULT 'running' CHECK (status IN ('running', 'complete')),
    scores      jsonb NOT NULL DEFAULT '{}'::jsonb,
    findings    jsonb NOT NULL DEFAULT '[]'::jsonb,
    created_by  text NOT NULL DEFAULT '',
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    version     int NOT NULL DEFAULT 1,
    CONSTRAINT app_review_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    -- A review dies with its capture: the capture is the evidence the report describes, so an
    -- orphan review would claim scores for something that no longer exists.
    CONSTRAINT app_review_capture_fk FOREIGN KEY (capture_id)
        REFERENCES app_capture (id) ON DELETE CASCADE
);

-- The capture's reviews, newest first (the latest read).
CREATE INDEX app_review_tenant_capture
    ON app_review (tenant_id, capture_id);

ALTER TABLE app_capture ENABLE ROW LEVEL SECURITY;
ALTER TABLE app_capture FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON app_capture FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE app_review ENABLE ROW LEVEL SECURITY;
ALTER TABLE app_review FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON app_review FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
