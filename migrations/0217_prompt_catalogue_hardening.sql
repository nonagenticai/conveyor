-- 0217_prompt_catalogue_hardening.sql — Unit 4 of the prompt-management plan: the catalogue
-- listing index and version lineage (SPEC D27). Expand-only: every new column is nullable, so
-- existing rows and the prior release's reads/writes satisfy every constraint unchanged.
--
-- 1. `prompt_tenant_key_version_idx` serves `list_prompts_tx`'s `ORDER BY key, version DESC`
--    within one tenant. `prompt_tenant_key_version_key` (0030) is the UNIQUE constraint on the
--    same columns ascending; this index matches the read order and is additive.
-- 2. Lineage: `superseded_by` names the version that replaced a retired row (set by
--    `activate_prompt_tx` when it retires the previous active version; validated in-tenant by
--    the application because an FK check bypasses RLS), `deprecation_note` records why, and the
--    CHECK refuses a self-succession. Neither column is set by a standalone retirement.
--
-- No new table: the migrator re-applies scripts/grants-runtime.sql after this file (0001's
-- rule); `prompt` is already tenant-isolated under FORCE ROW LEVEL SECURITY (0030).

CREATE INDEX prompt_tenant_key_version_idx ON prompt (tenant_id, key, version DESC);

ALTER TABLE prompt
    ADD COLUMN superseded_by    uuid,
    ADD COLUMN deprecation_note text;

ALTER TABLE prompt ADD CONSTRAINT prompt_superseded_by_fk
    FOREIGN KEY (superseded_by) REFERENCES prompt (id) ON DELETE SET NULL;

ALTER TABLE prompt ADD CONSTRAINT prompt_superseded_by_not_self
    CHECK (superseded_by IS NULL OR superseded_by <> id);
