-- 0277_dev_gate_set.sql — T6: the repository development gate set (SPEC_V2 §9.3, §12 T6; (renumbered from 0268 at the 2026-12-23 merge over lane/architecture-buildout 0267-0275)
-- docs/plans/inception/T6/02-architecture-design.md I4/I5/D3/D8; conveyor#3326).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- One row per tenant repository records the development gate set that arms the review, merge
-- and deploy path:
--
--   * protected_paths — repository paths a development change may not touch without its own
--                       gate_set_change approval (`.github/workflows/**`, `.github/CODEOWNERS`,
--                       the action boundary and policy store, the development family, ...);
--   * required_checks — the CI checks a development pull request must carry green;
--   * auto_merge      — whether the tenant explicitly arms auto-merge for this repository. An
--                       absent row is NOT a default: `dev.gate_set_get` answers `not_configured`
--                       until a tenant stores a row, and the merge gate alone carries the
--                       earned auto-merge policy.
--
-- The table is tenant-scoped with forced RLS, and one row per (tenant, repository). The action
-- `dev.gate_set_set` is a gated governance change (an approved `dev.gate_set_set` gate whose
-- target names this repository) and refuses the implementing project's principal or binding.

CREATE TABLE dev_gate_set (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id    uuid NOT NULL,
    protected_paths  jsonb NOT NULL DEFAULT '[]'::jsonb,
    required_checks  jsonb NOT NULL DEFAULT '[]'::jsonb,
    auto_merge       boolean NOT NULL DEFAULT false,
    updated_by       uuid,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT dev_gate_set_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE,
    CONSTRAINT dev_gate_set_one_per_repository UNIQUE (tenant_id, repository_id),
    CONSTRAINT dev_gate_set_protected_paths_is_array
        CHECK (jsonb_typeof(protected_paths) = 'array'),
    CONSTRAINT dev_gate_set_required_checks_is_array
        CHECK (jsonb_typeof(required_checks) = 'array')
);
CREATE INDEX dev_gate_set_tenant_repository_idx
    ON dev_gate_set (tenant_id, repository_id);

ALTER TABLE dev_gate_set ENABLE ROW LEVEL SECURITY;
ALTER TABLE dev_gate_set FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON dev_gate_set FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
