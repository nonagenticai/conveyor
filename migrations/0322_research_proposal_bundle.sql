-- 0285_research_proposal_bundle.sql — R20-O of the research capability (session-8
-- source-delta register S15; PLAN.md § R20-O; tracking issue #3423): the rich ProposalBundle.
--
-- An extraction proposal and an appraisal draft each carry, beside their payload, the proposal
-- bundle fields a reviewer needs: a classification (for example `primary`, `secondary`,
-- `uncertain`), a calibrated confidence in [0, 1], the alternatives the proposer considered,
-- and the validation issues the proposer recorded. Every column is optional on the wire; the
-- two arrays default to the empty array and the database CHECKs refuse a non-array payload or
-- an out-of-range confidence.
--
-- Expand only: four nullable/defaulted columns and their CHECKs on each of the two proposal
-- tables.
-- Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_extraction_proposal
    ADD COLUMN classification         text,
    ADD COLUMN calibrated_confidence  double precision,
    ADD COLUMN alternatives           jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN validation_issues      jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD CONSTRAINT research_extraction_proposal_classification_chk
        CHECK (classification IS NULL OR btrim(classification) <> ''),
    ADD CONSTRAINT research_extraction_proposal_calibrated_confidence_chk
        CHECK (calibrated_confidence IS NULL
               OR (calibrated_confidence >= 0.0 AND calibrated_confidence <= 1.0)),
    ADD CONSTRAINT research_extraction_proposal_alternatives_chk
        CHECK (jsonb_typeof(alternatives) = 'array'),
    ADD CONSTRAINT research_extraction_proposal_validation_issues_chk
        CHECK (jsonb_typeof(validation_issues) = 'array');

ALTER TABLE research_appraisal_draft
    ADD COLUMN classification         text,
    ADD COLUMN calibrated_confidence  double precision,
    ADD COLUMN alternatives           jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN validation_issues      jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD CONSTRAINT research_appraisal_draft_classification_chk
        CHECK (classification IS NULL OR btrim(classification) <> ''),
    ADD CONSTRAINT research_appraisal_draft_calibrated_confidence_chk
        CHECK (calibrated_confidence IS NULL
               OR (calibrated_confidence >= 0.0 AND calibrated_confidence <= 1.0)),
    ADD CONSTRAINT research_appraisal_draft_alternatives_chk
        CHECK (jsonb_typeof(alternatives) = 'array'),
    ADD CONSTRAINT research_appraisal_draft_validation_issues_chk
        CHECK (jsonb_typeof(validation_issues) = 'array');
