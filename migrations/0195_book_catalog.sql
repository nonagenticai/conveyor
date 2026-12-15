-- 0195_book_catalog.sql — the book campaign's catalogue: eight language editions per product and
-- the idempotent asset import manifest (D12 ruling 24; #2377 U2).
--
-- Expand-only: two new tenant-scoped tables, RLS ENABLE/FORCE with the standard
-- `tenant_isolation` policy. An edition row names the conveyor `document` that holds its EPUB
-- and/or audiobook MP3; `epub_present`/`audio_present` are the asset-presence bits the public
-- `/api/languages` parity row reads, while the action also requires the referenced document to
-- be active with an object key. `book_asset_import` is the checksum manifest each import writes
-- once per (product, language, kind, sha256), so a replay returns the existing document and
-- imports zero new rows.

CREATE TABLE book_edition (
    id                uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id         uuid NOT NULL DEFAULT app_current_tenant(),
    product_key       text NOT NULL CHECK (product_key ~ '^[a-z][a-z0-9_-]*$'),
    language          text NOT NULL CHECK (language IN ('en', 'nl', 'pl', 'fr', 'es', 'de', 'ar', 'he')),
    label             text NOT NULL CHECK (btrim(label) <> ''),
    native            text NOT NULL CHECK (btrim(native) <> ''),
    flag              text NOT NULL,
    dir               text NOT NULL DEFAULT 'ltr' CHECK (dir IN ('ltr', 'rtl')),
    cta               text NOT NULL,
    epub_document_id  uuid,
    audio_document_id uuid,
    epub_present      boolean NOT NULL DEFAULT false,
    audio_present     boolean NOT NULL DEFAULT false,
    bucket_key        text,
    version           bigint NOT NULL DEFAULT 1,
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT book_edition_product_language_key UNIQUE (tenant_id, product_key, language),
    CONSTRAINT book_edition_epub_document_fk
        FOREIGN KEY (epub_document_id) REFERENCES document (id) ON DELETE SET NULL,
    CONSTRAINT book_edition_audio_document_fk
        FOREIGN KEY (audio_document_id) REFERENCES document (id) ON DELETE SET NULL
);

CREATE INDEX book_edition_product_idx
    ON book_edition (tenant_id, product_key);

ALTER TABLE book_edition ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_edition FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_edition FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE book_asset_import (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    product_key     text NOT NULL CHECK (product_key ~ '^[a-z][a-z0-9_-]*$'),
    language        text NOT NULL CHECK (language IN ('en', 'nl', 'pl', 'fr', 'es', 'de', 'ar', 'he')),
    asset_kind      text NOT NULL CHECK (asset_kind IN ('epub', 'audio')),
    source_bucket   text NOT NULL CHECK (btrim(source_bucket) <> ''),
    source_key      text NOT NULL CHECK (btrim(source_key) <> ''),
    content_sha256  text NOT NULL CHECK (content_sha256 ~ '^[0-9a-f]{64}$'),
    byte_len        bigint NOT NULL CHECK (byte_len >= 0),
    document_id     uuid NOT NULL,
    imported_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT book_asset_import_idempotency_key
        UNIQUE (tenant_id, product_key, language, asset_kind, content_sha256),
    CONSTRAINT book_asset_import_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id) ON DELETE RESTRICT
);

CREATE INDEX book_asset_import_document_idx
    ON book_asset_import (tenant_id, document_id);

ALTER TABLE book_asset_import ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_asset_import FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_asset_import FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
