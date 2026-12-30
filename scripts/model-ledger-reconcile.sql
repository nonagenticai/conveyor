-- model-ledger-reconcile.sql — RQ-08, one project's runs after the fact: every successful
-- model-calling step has its `inference_call` row, and every run that called a model declared a
-- spend budget (SPEC_V2 §7.5, D45). SELECT-only; returns no row when the project reconciles.
--
--   $1 uuid     tenant id
--   $2 uuid     project id
--   $3 text[]   the capturing actions (`ActionSpec::captures_usage`) of the deployed registry
--
-- The budget sources are the ones `conveyor_store::inference::run_budget_tx` resolves: the run's
-- `inputs.limits`, the binding's `meta.limits` and the binding's pinned release. Only a
-- non-negative JSON number is a declaration.
--
-- Limit: a step whose own `action` is not capturing but which called a model through a tool is
-- covered by the budget half only. Test: crates/actions/tests/model_ledger_reconcile.rs.
WITH project_run AS (
    SELECT r.id,
           EXISTS (
               SELECT 1
                 FROM (VALUES (r.inputs -> 'limits' -> 'cost_budget_usd'),
                              (b.meta -> 'limits' -> 'cost_budget_usd'),
                              (b.release_snapshot -> 'anatomy' -> 'limits' -> 'cost_budget_usd')
                      ) AS declared (budget)
                WHERE CASE WHEN jsonb_typeof(declared.budget) = 'number'
                           THEN (declared.budget #>> '{}')::numeric >= 0
                           ELSE false END
           ) AS budgeted
      FROM run r
      LEFT JOIN job_binding b ON b.tenant_id = r.tenant_id AND b.id = r.job_binding_id
     WHERE r.tenant_id = $1 AND r.project_id = $2
),
model_step AS (
    SELECT s.run_id, s.id
      FROM run_step s
      JOIN project_run p ON p.id = s.run_id
     WHERE s.tenant_id = $1 AND s.status = 'succeeded' AND s.action = ANY ($3)
)
SELECT 'model_step_without_ledger_row' AS violation, m.run_id, m.id AS run_step_id
  FROM model_step m
 WHERE NOT EXISTS (
           SELECT 1 FROM inference_call c
            WHERE c.tenant_id = $1 AND c.run_id = m.run_id AND c.run_step_id = m.id
              AND c.outcome = 'ok')
UNION ALL
SELECT 'model_run_without_budget', p.id, NULL::uuid
  FROM project_run p
 WHERE NOT p.budgeted
   AND (EXISTS (SELECT 1 FROM inference_call c WHERE c.tenant_id = $1 AND c.run_id = p.id)
        OR EXISTS (SELECT 1 FROM model_step m WHERE m.run_id = p.id))
 ORDER BY violation, run_id, run_step_id
