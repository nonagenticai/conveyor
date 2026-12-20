-- 0217_prompt_audit_identity.sql — Unit 1: a prompt-audit finding can name the recipe version and
-- section it was found in (SPEC D27 / S16).
--
-- Expand-only (migrations/README.md "Expand/contract is mandatory"): four nullable columns are
-- added to `prompt_audit_finding`, so the prior release's insert (which names none of them) keeps
-- working against this schema. Every new CHECK is satisfied by the existing all-NULL rows:
--
-- * `section_sha256` is SHA-256 of the section's template text, lower-case hex (64 chars);
-- * the identity is all-or-none: a finding carries a recipe identity (key, version, position and
--   section sha) together or not at all.
--
-- Nothing is dropped or narrowed; no grant is repeated here (apps/server's migrate re-applies
-- scripts/grants-runtime.sql after the last migration, as 0030 and 0062 state).

ALTER TABLE prompt_audit_finding
    ADD COLUMN prompt_key text,
    ADD COLUMN prompt_version int,
    ADD COLUMN section_position int,
    ADD COLUMN section_sha256 text;

ALTER TABLE prompt_audit_finding
    ADD CONSTRAINT prompt_audit_finding_section_sha256_check
        CHECK (section_sha256 IS NULL OR section_sha256 ~ '^[0-9a-f]{64}$'),
    ADD CONSTRAINT prompt_audit_finding_recipe_identity_all_or_none
        CHECK (
            (prompt_key IS NULL AND prompt_version IS NULL
             AND section_position IS NULL AND section_sha256 IS NULL)
            OR
            (prompt_key IS NOT NULL AND prompt_version IS NOT NULL
             AND section_position IS NOT NULL AND section_sha256 IS NOT NULL)
        );
