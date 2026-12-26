-- 0258_research_packs.sql — R13-A of the research capability: the capability-pack primitive
-- (docs/plans/research-capability/README.md §2.1/§4.3; PLAN.md § R13-A; tracking issue #3423).
--
-- A capability pack is the independently entitled middle layer between the always-installed
-- research kernel and a tenant solution profile: a named, versioned-by-install bundle of
-- methods, frameworks, schemas and primitives a tenant installs by key. The built-in
-- catalogue lives in `crates/store/src/research_pack.rs`; an installed pack is one append-only
-- tenant row whose `definition` copies the catalogue definition it was installed from.
--
--   research_pack — one installed capability pack (tenant-scoped, append-only: an installed
--                   pack is a fact; there is no edit and no uninstall).
--
-- Tenant-scoped with ENABLE + FORCE RLS and tenant-composite constraints; append-only (the
-- runtime grants revoke UPDATE/DELETE and the trigger below refuses them at the database).
--
-- Expand-only: one new tenant-scoped table and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

-- ── research_pack — one installed capability pack ─────────────────────────────────────────
CREATE TABLE research_pack (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    key          text NOT NULL CHECK (key ~ '^[a-z][a-z0-9_-]{1,63}$'),
    name         text NOT NULL CHECK (btrim(name) <> ''),
    description  text NOT NULL DEFAULT '',
    definition   jsonb NOT NULL CHECK (jsonb_typeof(definition) = 'object'),
    installed_by uuid,
    installed_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_pack_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_pack_installed_by_fk FOREIGN KEY (installed_by)
        REFERENCES app_user (id),
    CONSTRAINT research_pack_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_pack_tenant_key_key UNIQUE (tenant_id, key)
);
CREATE INDEX research_pack_tenant_idx
    ON research_pack (tenant_id, installed_at DESC, id DESC);

ALTER TABLE research_pack ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_pack FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_pack FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_pack_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, an install is a new fact',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'an installed research pack is never edited or uninstalled';
END;
$$;

CREATE TRIGGER research_pack_immutable
    BEFORE UPDATE OR DELETE ON research_pack
    FOR EACH ROW EXECUTE FUNCTION refuse_research_pack_rewrite();
