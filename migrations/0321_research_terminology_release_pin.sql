-- 0284_research_terminology_release_pin.sql — R20-I of the research capability (session-8
-- source-delta register S9; PLAN.md § R20-I; tracking issue #3423): terminology release pinning.
--
-- A terminology mapping's two terms are `ConceptRef(system, release, code)`: the vocabulary and
-- code already exist (`from_vocabulary`/`from_code`, `to_vocabulary`/`to_code`); this migration
-- adds the optional release pin on both sides — the system and the release the code was read
-- from (`from_system`, `from_release`, `to_system`, `to_release`). A mapping without a pin
-- keeps its legacy shape (all four columns NULL); a pinned mapping carries a complete non-empty
-- `(system, release)` pair on the side it pins, so the manifest hash and
-- `research.mapping_diff` can compare the same codes across two releases of a system.
--
-- Expand only: four nullable columns, their completeness CHECKs and one index for the diff.
-- Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_terminology_mapping
    ADD COLUMN from_system  text,
    ADD COLUMN from_release text,
    ADD COLUMN to_system    text,
    ADD COLUMN to_release   text,
    ADD CONSTRAINT research_terminology_mapping_from_release_chk CHECK (
        (from_system IS NULL AND from_release IS NULL)
        OR (from_system IS NOT NULL AND from_release IS NOT NULL
            AND btrim(from_system) <> '' AND btrim(from_release) <> '')
    ),
    ADD CONSTRAINT research_terminology_mapping_to_release_chk CHECK (
        (to_system IS NULL AND to_release IS NULL)
        OR (to_system IS NOT NULL AND to_release IS NOT NULL
            AND btrim(to_system) <> '' AND btrim(to_release) <> '')
    );

CREATE INDEX research_terminology_mapping_release_idx
    ON research_terminology_mapping (tenant_id, project_id, from_system, from_release)
    WHERE from_release IS NOT NULL;
