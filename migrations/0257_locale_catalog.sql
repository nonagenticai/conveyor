-- 0257_locale_catalog.sql — Wave E.5: tenant-scoped i18n locale catalogue (local build-out).
--
-- Local build-out of the remaining seven locales (owner lifted ruling 26 on 2026-12-22 for
-- local Wave E definitions only; published pages and the external `websites` repository stay
-- live-pending). Three tenant-scoped tables:
--
--   * `i18n_locale` — one row per supported locale a tenant declares: the eight merqi.nl
--     locales `ar`, `de`, `en`, `es`, `fr`, `he`, `nl`, `pl`. RTL is the right-to-left pair
--     `ar`/`he` and is pinned by CHECK (`rtl = (code IN ('ar', 'he'))`, direction agrees);
--   * `i18n_catalogue` — one locale's catalogue header for a catalogue key and optional page
--     route: its required key set, key-complete flag, draft/published status and version.
--     A published catalogue must be key-complete (`complete AND entry_count > 0`), so an
--     incomplete catalogue cannot be stored as published even if the action layer is bypassed;
--   * `i18n_catalogue_entry` — the key/value entries under a catalogue, bound by the
--     tenant-composite FK `(tenant_id, catalogue_id)`; a key is unique per catalogue.
--
-- Expand-only (new tables and indexes only; no existing table is altered). Forward only:
-- never edit after this slice closes (migrations/README.md). Every table carries `tenant_id`
-- and ENABLE + FORCE ROW LEVEL SECURITY on `app_current_tenant()` (the 0247–0250 pattern),
-- and every store statement also binds `tenant_id` explicitly. The schema-wide runtime GRANT
-- in `scripts/grants-runtime.sql` covers the new tables; no explicit grant line is needed.
--
-- Tenant-composite FKs (`(tenant_id, x)` -> `(tenant_id, id)`) bind `i18n_catalogue` to
-- `i18n_locale` by `(tenant_id, code)` (the locale table carries the unique key) and
-- `i18n_catalogue_entry` to `i18n_catalogue` by `(tenant_id, id)`, so an FK check cannot cross
-- tenants.

-- ── i18n_locale — one declared supported locale per tenant ────────────────────────────────
CREATE TABLE i18n_locale (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    code             text NOT NULL
                     CHECK (code IN ('ar', 'de', 'en', 'es', 'fr', 'he', 'nl', 'pl')),
    name             text NOT NULL CHECK (btrim(name) <> ''),
    direction        text NOT NULL CHECK (direction IN ('ltr', 'rtl')),
    rtl              boolean NOT NULL DEFAULT false,
    enabled          boolean NOT NULL DEFAULT true,
    version          bigint NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by       uuid,
    updated_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT i18n_locale_rtl_shape
        CHECK (rtl = (code IN ('ar', 'he'))),
    CONSTRAINT i18n_locale_direction_shape
        CHECK ((rtl AND direction = 'rtl') OR (NOT rtl AND direction = 'ltr')),
    CONSTRAINT i18n_locale_tenant_code_key UNIQUE (tenant_id, code),
    CONSTRAINT i18n_locale_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT i18n_locale_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT i18n_locale_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT i18n_locale_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id)
);

ALTER TABLE i18n_locale ENABLE ROW LEVEL SECURITY;
ALTER TABLE i18n_locale FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON i18n_locale FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── i18n_catalogue — one locale's catalogue header ────────────────────────────────────────
CREATE TABLE i18n_catalogue (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    locale_code      text NOT NULL,
    catalogue_key    text NOT NULL CHECK (btrim(catalogue_key) <> ''),
    page_route       text,
    title            text,
    required_keys    jsonb NOT NULL DEFAULT '[]'::jsonb
                     CHECK (jsonb_typeof(required_keys) = 'array'),
    status           text NOT NULL DEFAULT 'draft'
                     CHECK (status IN ('draft', 'published')),
    complete         boolean NOT NULL DEFAULT false,
    entry_count      integer NOT NULL DEFAULT 0 CHECK (entry_count >= 0),
    version          bigint NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by       uuid,
    updated_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT i18n_catalogue_published_complete
        CHECK (status <> 'published' OR (complete AND entry_count > 0)),
    CONSTRAINT i18n_catalogue_page_route_shape
        CHECK (page_route IS NULL
               OR page_route = '/'
               OR (page_route LIKE '/%' AND page_route NOT LIKE '%/')),
    CONSTRAINT i18n_catalogue_tenant_key
        UNIQUE (tenant_id, catalogue_key, locale_code),
    CONSTRAINT i18n_catalogue_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT i18n_catalogue_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT i18n_catalogue_locale_fk
        FOREIGN KEY (tenant_id, locale_code)
        REFERENCES i18n_locale (tenant_id, code),
    CONSTRAINT i18n_catalogue_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT i18n_catalogue_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id)
);

CREATE INDEX i18n_catalogue_tenant_created_idx
    ON i18n_catalogue (tenant_id, created_at DESC, id);
CREATE INDEX i18n_catalogue_locale_idx
    ON i18n_catalogue (tenant_id, locale_code);
CREATE INDEX i18n_catalogue_page_route_idx
    ON i18n_catalogue (tenant_id, page_route)
    WHERE page_route IS NOT NULL;

ALTER TABLE i18n_catalogue ENABLE ROW LEVEL SECURITY;
ALTER TABLE i18n_catalogue FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON i18n_catalogue FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── i18n_catalogue_entry — key/value entries under one catalogue ──────────────────────────
CREATE TABLE i18n_catalogue_entry (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    catalogue_id     uuid NOT NULL,
    key              text NOT NULL CHECK (btrim(key) <> ''),
    value            text NOT NULL CHECK (btrim(value) <> ''),
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT i18n_catalogue_entry_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT i18n_catalogue_entry_catalogue_fk
        FOREIGN KEY (tenant_id, catalogue_id)
        REFERENCES i18n_catalogue (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT i18n_catalogue_entry_key_key
        UNIQUE (tenant_id, catalogue_id, key)
);

CREATE INDEX i18n_catalogue_entry_catalogue_idx
    ON i18n_catalogue_entry (tenant_id, catalogue_id, key);

ALTER TABLE i18n_catalogue_entry ENABLE ROW LEVEL SECURITY;
ALTER TABLE i18n_catalogue_entry FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON i18n_catalogue_entry FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
