-- 0218_prompt_finding_apply.sql — Unit 2: a prompt-audit finding applied to its recipe records
-- who applied it, when, and the draft prompt version the application created (SPEC D23 / S16).
--
-- Expand-only (migrations/README.md "Expand/contract is mandatory"): three nullable columns are
-- added to `prompt_audit_finding`, so the prior release's SELECT/INSERT/UPDATE (which name none of
-- them) keeps working against this schema. Nothing is dropped or narrowed; existing rows carry
-- NULL in all three.
--
-- `applied_prompt_id` names the new `draft` version `prompt_findings.apply` created from the
-- finding. The FK is `ON DELETE SET NULL` rather than plain `REFERENCES`: `prompt_recipes.discard`
-- may later delete that draft (it deletes drafts only), and the finding's `applied` decision must
-- survive the draft being discarded.
--
-- Grants are NOT repeated here: apps/server's migrate re-applies scripts/grants-runtime.sql after
-- the last migration, exactly as 0030 and 0062 state.

ALTER TABLE prompt_audit_finding
    ADD COLUMN applied_by uuid,
    ADD COLUMN applied_at timestamptz,
    ADD COLUMN applied_prompt_id uuid REFERENCES prompt (id) ON DELETE SET NULL;
