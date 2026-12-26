-- 0290_research_synthesis_survival_methods.sql — R20-H and R20-J of the research capability
-- (session-8 source-delta register S8 and S10; PLAN.md § R20-H / § R20-J; tracking issue #3423):
-- the evidence-synthesis depth and survival/economic method vocabulary.
--
-- The analysis method vocabulary grows from fifteen to twenty-two:
--
--   R20-H  meta_regression, raw_arm_meta       (REML/HK pooling, prediction intervals,
--                                               subgroup/meta-regression, Egger/PET-PEESE,
--                                               raw-arm measures with zero-cell handling);
--   R20-J  survival_fit, partitioned_survival, evpi, ceac, ceaf  (Kaplan-Meier/RMST,
--                                               partitioned survival, EVPI/CEAC/CEAF).
--
-- Expand-only: the CHECK is widened to a strict superset (no row is dropped or rewritten).
-- Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_analysis_spec
    DROP CONSTRAINT IF EXISTS research_analysis_spec_method_check;

ALTER TABLE research_analysis_spec
    ADD CONSTRAINT research_analysis_spec_method_check CHECK (method IN (
        'meta_analysis', 'confidence_interval', 'trend',
        'formal_translate', 'formal_verify', 'lean4_check', 'lean4_prove',
        'diagnostic_accuracy', 'decision_tree', 'markov_cohort', 'experiment',
        'cost_effectiveness', 'budget_impact', 'rate_meta',
        'probabilistic_analysis',
        'meta_regression', 'raw_arm_meta',
        'survival_fit', 'partitioned_survival', 'evpi', 'ceac', 'ceaf'
    ));
