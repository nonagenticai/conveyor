-- 0263_artifact_type_chart_extent.sql — WP-EXTENT: the TOGAF chart core-vs-extension
-- distinction on seeded diagram `artifact_type` rows.
--
-- Forward only: never edited after this slice closes (migrations/README.md).
--
-- Why: the adopted artifact taxonomy
-- (`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md` §1 "Chart groups")
-- records the TOGAF chart's four groups — catalogues, matrices, core diagrams and extension
-- diagrams — and names the chart's core/extension distinction as a gap: `artifact_type` stores
-- `artifact_kind` (catalog, matrix, diagram, principles_catalog) and `mandatory`, but no column
-- records which diagrams are core and which are extension. The chart itself is committed at
-- `docs/conveyor-strategy-architecture-2026-12-19/04-originals/TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`
-- (Slide 58; summary in `03-sources/01-deck-togaf-adm-non-agentic.md`), which places 19 of the
-- 24 seeded diagrams under "Core Diagrams" or "Extension Diagrams".
--
-- Honest model: `chart_extent` is nullable and carries `core` or `extension` only for a
-- `diagram` row. Catalogues and matrices are their own chart groups (not core/extension
-- diagrams), so their extent is NULL; the five seeded diagrams the committed chart does not
-- place in either group (`principle_derivation`, `principle_realization`, `class_diagram`,
-- `sequence_diagram`, `value_stream_stages`) stay NULL (unmeasured), never guessed. The
-- constraint refuses an extent on any non-diagram kind and refuses a value outside the two.
--
-- Expand-only: one nullable column and a CHECK every existing row satisfies (all existing rows
-- are NULL before the backfill), no table/column dropped or renamed. `artifact_type` is FORCE
-- RLS, so the UPDATE runs with `app.current_tenant` unset and the policy refuses it: backfill
-- under NO FORCE and restore FORCE (the 0102/0117/0243 pattern). Idempotent: ADD COLUMN IF NOT
-- EXISTS carries its named CHECK, and the UPDATE assigns only rows whose chart_extent IS NULL.

ALTER TABLE artifact_type
    ADD COLUMN IF NOT EXISTS chart_extent text
        CONSTRAINT artifact_type_chart_extent_check CHECK (
            chart_extent IS NULL
            OR (artifact_kind = 'diagram' AND chart_extent IN ('core', 'extension'))
        );

COMMENT ON COLUMN artifact_type.chart_extent IS
    'TOGAF chart core-vs-extension extent of a diagram artifact_type (core | extension); NULL '
    'for catalogues/matrices and for diagrams the committed chart does not classify (0263).';

ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;

UPDATE artifact_type AS t
   SET chart_extent = v.chart_extent
  FROM (VALUES
    -- Core Diagrams (TOGAF artifact reference chart, Slide 58).
    ('solution_concept',                'core'),
    ('project_context_diagram',         'core'),
    ('benefits_diagram',                'core'),
    ('business_footprint',              'core'),
    ('functional_decomposition',        'core'),
    ('business_capability_map',         'core'),
    ('conceptual_data',                 'core'),
    ('logical_data',                    'core'),
    ('data_dissemination',              'core'),
    ('application_communication',       'core'),
    ('application_use_case',            'core'),
    ('platform_decomposition',          'core'),
    ('environments_locations',          'core'),
    -- Extension Diagrams (TOGAF artifact reference chart, Slide 58).
    ('business_use_case',               'extension'),
    ('process_flow',                    'extension'),
    ('process_application_realization', 'extension'),
    ('application_migration',           'extension'),
    ('software_distribution',           'extension'),
    ('processing',                      'extension')
 ) AS v(key, chart_extent)
 WHERE t.key = v.key
   AND t.artifact_kind = 'diagram'
   AND t.chart_extent IS NULL;

ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;
