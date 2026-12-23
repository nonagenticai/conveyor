-- 0270_research_terminology_mapping_metadata.sql — R16-A of the research capability: effective
-- interval and licence / display class on a terminology mapping
-- (docs/plans/research-capability/README.md §2.3; tracking issue #3423).
--
-- A cross-vocabulary mapping may declare when it is effective (`effective_from` / `effective_to`)
-- and the licence and display classes of the mapped content. The display class is the closed
-- `public | internal | confidential | restricted` vocabulary (the same as a rights snapshot's
-- display class), and the effective interval must not run backwards.
--
-- Expand-only: four nullable columns and two CHECK constraints on an existing append-only,
-- forced-RLS table (the row is still immutable once written). Forward only: never edit after this
-- slice closes (CONTRACT §2).

ALTER TABLE research_terminology_mapping
    ADD COLUMN effective_from timestamptz,
    ADD COLUMN effective_to   timestamptz,
    ADD COLUMN licence_class  text,
    ADD COLUMN display_class  text;

ALTER TABLE research_terminology_mapping
    ADD CONSTRAINT research_terminology_mapping_display_class_check
        CHECK (display_class IS NULL
               OR display_class IN ('public', 'internal', 'confidential', 'restricted'));

ALTER TABLE research_terminology_mapping
    ADD CONSTRAINT research_terminology_mapping_effective_range_check
        CHECK (effective_from IS NULL OR effective_to IS NULL OR effective_to >= effective_from);
