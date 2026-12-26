-- 0247_research_profile.sql — R1 of the research capability: the tenant research profile
-- (docs/plans/research-capability/README.md §4.3 item 9; tracking issue #3423).
--
-- A research profile is the tenant's solution profile for one field: vocabulary, question/
-- eligibility/extraction/appraisal/outcome schemas, allowed transitions and gates, role
-- mappings, report templates, enabled methods, terminology bindings, interpretation ceiling and
-- retention/rights policy — all carried in `definition` jsonb. Versions are rows: a version is
-- written once with its canonical content hash and is immutable; the only in-place transition
-- is `status` (draft -> active -> superseded). The runtime role therefore keeps UPDATE on the
-- lifecycle columns only and no DELETE (scripts/grants-runtime.sql), so an application bug
-- cannot rewrite a definition a project pinned.
--
-- A project pins one profile version (`research_profile_pin`). Activating a newer version
-- supersedes the old row's status without touching its definition or hash, so a pinned project
-- stays reproducible. A pin names an activated version (active or superseded), never a draft —
-- the store refuses the draft (`profile_version_not_activated`), and the FK keeps the version
-- row alive because a superseded row is never deleted.
--
-- Expand-only: three new tenant-scoped tables (ENABLE + FORCE RLS, tenant-composite FKs) and
-- the `(tenant_id, id)` unique target `project` needs for the composite pin FK (the 0238
-- pattern). Forward only: never edit after this slice closes (CONTRACT §2).

-- The GTM engine migration (0249) adds the same composite unique target earlier when the
-- architecture buildout migrations are present; add it only when absent (the 2026-12-25 merge
-- renumbered this lane after main's 0247-0266).
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
         WHERE conrelid = 'project'::regclass AND conname = 'project_tenant_id_key'
    ) THEN
        ALTER TABLE project ADD CONSTRAINT project_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
END $$;

-- ── research_profile — the profile identity per tenant ───────────────────────────────────
CREATE TABLE research_profile (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    key         text NOT NULL CHECK (key ~ '^[a-z][a-z0-9_-]{1,63}$'),
    name        text NOT NULL CHECK (btrim(name) <> ''),
    description text NOT NULL DEFAULT '',
    status      text NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired')),
    meta        jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    version     bigint NOT NULL DEFAULT 1,
    created_by  uuid,
    updated_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_profile_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_profile_created_by_fk FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT research_profile_updated_by_fk FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT research_profile_tenant_key UNIQUE (tenant_id, key),
    CONSTRAINT research_profile_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_profile_status_idx ON research_profile (tenant_id, status, key);

ALTER TABLE research_profile ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_profile FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_profile FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_profile_version — one immutable definition per version number ───────────────
CREATE TABLE research_profile_version (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    profile_id   uuid NOT NULL,
    version_no   integer NOT NULL CHECK (version_no >= 1),
    definition   jsonb NOT NULL CHECK (jsonb_typeof(definition) = 'object'),
    content_hash text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    status       text NOT NULL DEFAULT 'draft'
                 CHECK (status IN ('draft', 'active', 'superseded')),
    activated_by uuid,
    activated_at timestamptz,
    created_by   uuid,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_profile_version_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_profile_version_profile_fk FOREIGN KEY (tenant_id, profile_id)
        REFERENCES research_profile (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_profile_version_activated_by_fk FOREIGN KEY (activated_by)
        REFERENCES app_user (id),
    CONSTRAINT research_profile_version_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_profile_version_number UNIQUE (tenant_id, profile_id, version_no),
    CONSTRAINT research_profile_version_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_profile_version_activated_check CHECK (
        status = 'draft' OR (activated_by IS NOT NULL AND activated_at IS NOT NULL)
    )
);
-- One active version per profile: the partial unique index is the constraint the activation
-- path relies on after it supersedes the prior active row.
CREATE UNIQUE INDEX research_profile_version_one_active
    ON research_profile_version (tenant_id, profile_id) WHERE status = 'active';
CREATE INDEX research_profile_version_profile_idx
    ON research_profile_version (tenant_id, profile_id, version_no DESC);

ALTER TABLE research_profile_version ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_profile_version FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_profile_version FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_profile_pin — the project's pinned profile version ──────────────────────────
CREATE TABLE research_profile_pin (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    project_id         uuid NOT NULL,
    profile_version_id uuid NOT NULL,
    pinned_by          uuid,
    pinned_at          timestamptz NOT NULL DEFAULT now(),
    version            bigint NOT NULL DEFAULT 1,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_profile_pin_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_profile_pin_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_profile_pin_version_fk FOREIGN KEY (tenant_id, profile_version_id)
        REFERENCES research_profile_version (tenant_id, id),
    CONSTRAINT research_profile_pin_pinned_by_fk FOREIGN KEY (pinned_by) REFERENCES app_user (id),
    CONSTRAINT research_profile_pin_project_unique UNIQUE (tenant_id, project_id)
);
CREATE INDEX research_profile_pin_version_idx
    ON research_profile_pin (tenant_id, profile_version_id);

ALTER TABLE research_profile_pin ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_profile_pin FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_profile_pin FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
