-- conveyor#1577: a converted BPMN gateway carries the outcomes its model declares.
--
-- Expand-only: a new jsonb column with a default, so the prior release reads and writes it
-- untouched (an empty object is "no routing" and the executor keeps the linear next position).
--
-- Shape (the converter writes it): the gateway's outcome label -> target, where a target is
-- either a forward/backward step position or a named end event, plus the default outcome and
-- the traversal bound:
--   {"outcomes":{"approved":{"position":3},"rejected":{"end":"end_revised"}},
--    "default":"approved","max_traversals":20}
ALTER TABLE process_step
    ADD COLUMN routing jsonb NOT NULL DEFAULT '{}'::jsonb;

COMMENT ON COLUMN process_step.routing IS
    'The outcomes a converted BPMN gateway declares (#1577); {} keeps the linear next position.';
