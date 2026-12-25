-- 0265_research_vocabularies.sql — R16-A of the research capability: widen the closed source-kind
-- and screening-decision vocabularies (docs/plans/research-capability/README.md §4.3 items 3–4;
-- tracking issue #3423).
--
-- One field-neutral kernel serves every consumer profile, so the closed `research_source.kind`
-- vocabulary is the union of the profiles' vocabularies: the original core kinds plus the
-- business, computer-science, legal and health-technology-assessment kinds. A screening decision
-- or adjudication may record `uncertain` alongside `include | exclude | maybe`.
--
-- Expand-only: two CHECK constraints are widened to strict supersets (no row is dropped or
-- rewritten). Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_source
    DROP CONSTRAINT IF EXISTS research_source_kind_check;

ALTER TABLE research_source
    ADD CONSTRAINT research_source_kind_check CHECK (kind IN (
        'journal_article', 'book', 'book_chapter', 'report', 'guideline', 'regulation',
        'statute', 'standard', 'preprint', 'dataset', 'web_page', 'other',
        'market_report', 'customer_data', 'competitor_source', 'survey', 'internal_document',
        'web_capture',
        'paper', 'repo', 'benchmark',
        'case_law', 'secondary',
        'clinical_trial', 'systematic_review', 'hta_report', 'registry', 'economic_model'
    ));

ALTER TABLE research_screening_decision
    DROP CONSTRAINT IF EXISTS research_screening_decision_decision_check;

ALTER TABLE research_screening_decision
    ADD CONSTRAINT research_screening_decision_decision_check
        CHECK (decision IN ('include', 'exclude', 'maybe', 'uncertain'));

ALTER TABLE research_screening_adjudication
    DROP CONSTRAINT IF EXISTS research_screening_adjudication_decision_check;

ALTER TABLE research_screening_adjudication
    ADD CONSTRAINT research_screening_adjudication_decision_check
        CHECK (decision IN ('include', 'exclude', 'maybe', 'uncertain'));
