-- 0261_research_analysis_methods_2.sql — R14-B of the research capability: AHTAPol healthcare
-- depth (docs/plans/research-capability/README.md §4.3; PLAN.md § R14-B; tracking issue
-- #3423).
--
-- The analysis method vocabulary grows from eleven to fourteen with three deterministic
-- in-process engines:
--
--   cost_effectiveness — two arms (cost, effect) and willingness-to-pay → incremental cost,
--                        incremental effect, ICER, net monetary benefit and quadrant.
--   budget_impact      — population, yearly uptake, annual unit cost and discounting →
--                        yearly treated/cost rows, total cost and discounted total cost.
--   rate_meta          — study event counts (events, n) with a logit or Freeman-Tukey
--                        transform → pooled proportion, CI, Cochran's Q and I².
--
-- Expand-only: the check constraint is widened to a strict superset of the eleven methods that
-- existed (no row is dropped or rewritten). Forward only: never edit after this slice closes
-- (CONTRACT §2).

ALTER TABLE research_analysis_spec
    DROP CONSTRAINT IF EXISTS research_analysis_spec_method_check;

ALTER TABLE research_analysis_spec
    ADD CONSTRAINT research_analysis_spec_method_check CHECK (method IN (
        'meta_analysis', 'confidence_interval', 'trend',
        'formal_translate', 'formal_verify', 'lean4_check', 'lean4_prove',
        'diagnostic_accuracy', 'decision_tree', 'markov_cohort', 'experiment',
        'cost_effectiveness', 'budget_impact', 'rate_meta'
    ));
