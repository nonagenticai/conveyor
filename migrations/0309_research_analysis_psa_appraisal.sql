-- 0266_research_analysis_psa_appraisal.sql — R16-A of the research capability: probabilistic
-- analysis method and two appraisal frameworks (docs/plans/research-capability/README.md §4.3
-- items 7 and 9; PLAN.md § R14/R15; tracking issue #3423).
--
-- The analysis method vocabulary grows from fourteen to fifteen with `probabilistic_analysis`
-- (seeded Monte Carlo / probabilistic sensitivity analysis). The appraisal framework vocabulary
-- grows from four to six with `etd` (evidence to decision) and `model_structure`.
--
-- Expand-only: both CHECK constraints are widened to strict supersets (no row is dropped or
-- rewritten). Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_analysis_spec
    DROP CONSTRAINT IF EXISTS research_analysis_spec_method_check;

ALTER TABLE research_analysis_spec
    ADD CONSTRAINT research_analysis_spec_method_check CHECK (method IN (
        'meta_analysis', 'confidence_interval', 'trend',
        'formal_translate', 'formal_verify', 'lean4_check', 'lean4_prove',
        'diagnostic_accuracy', 'decision_tree', 'markov_cohort', 'experiment',
        'cost_effectiveness', 'budget_impact', 'rate_meta',
        'probabilistic_analysis'
    ));

ALTER TABLE research_appraisal_draft
    DROP CONSTRAINT IF EXISTS research_appraisal_draft_framework_check;

ALTER TABLE research_appraisal_draft
    ADD CONSTRAINT research_appraisal_draft_framework_check CHECK (framework IN (
        'rob', 'grade', 'agree', 'applicability', 'etd', 'model_structure'
    ));
