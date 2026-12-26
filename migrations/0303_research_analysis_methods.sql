-- 0260_research_analysis_methods.sql — R13-C of the research capability: wider analysis engines
-- (docs/plans/research-capability/README.md §4.3 item 7; PLAN.md § R13-C; tracking issue
-- #3423).
--
-- The analysis method vocabulary grows from seven to eleven: the R5 meta-analysis /
-- confidence-interval / trend engines and the formal / Lean 4 engines gain four deterministic
-- in-process engines:
--
--   diagnostic_accuracy — 2x2 counts (tp, fp, fn, tn) → sensitivity, specificity, PPV, NPV,
--                         likelihood ratios, accuracy and prevalence.
--   decision_tree       — expected cost, expected QALY and the incremental cost-effectiveness
--                         ratio (ICER) of a chance tree against its comparator.
--   markov_cohort       — a cohort Markov model (states, transition matrix, cycles, costs,
--                         utilities, discounting) → total cost, QALYs and, with a comparator,
--                         the incremental figures and ICER.
--   experiment          — a two-arm experiment (n, mean, sd per arm) → difference in means,
--                         standard error, z statistic, two-sided p-value and confidence interval.
--
-- Expand-only: the check constraint is widened to a strict superset of the seven methods that
-- existed (no row is dropped or rewritten). Forward only: never edit after this slice closes
-- (CONTRACT §2).

ALTER TABLE research_analysis_spec
    DROP CONSTRAINT IF EXISTS research_analysis_spec_method_check;

ALTER TABLE research_analysis_spec
    ADD CONSTRAINT research_analysis_spec_method_check CHECK (method IN (
        'meta_analysis', 'confidence_interval', 'trend',
        'formal_translate', 'formal_verify', 'lean4_check', 'lean4_prove',
        'diagnostic_accuracy', 'decision_tree', 'markov_cohort', 'experiment'
    ));
