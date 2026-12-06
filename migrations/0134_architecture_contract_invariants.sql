-- 0134 — the architecture contract invariants: the actions it enacts and its terminal reason.
--
-- conveyor#1575 P3: a contract is the vocabulary of the actions it enacts. The declaration is
-- authored in the contract body (`enacting_actions`) and projected into this typed column at
-- request time; `architecture.contracts_approve` refuses an empty set and any action that is not
-- a registered `architecture.*` action.
--
-- conveyor#1575 P4.2: a superseded contract with no successor is terminal, and the record says
-- why. No action writes a superseded historical row; the repair is this deterministic backfill,
-- and it records the same reason for every row it touches rather than inventing a successor.
--
-- Expand-only: two new columns (one defaulted, one nullable), so the prior release reads and
-- writes unchanged.
ALTER TABLE architecture_contract
    ADD COLUMN enacting_actions text[] NOT NULL DEFAULT '{}',
    ADD COLUMN terminal_reason text;

UPDATE architecture_contract c
   SET terminal_reason = 'superseded without a successor before the terminal-reason requirement; recorded by the conveyor#1575 repair'
 WHERE c.status = 'superseded'
   AND c.superseded_by_id IS NULL
   AND NOT EXISTS (
       SELECT 1 FROM architecture_contract s
        WHERE s.tenant_id = c.tenant_id AND s.supersedes_id = c.id
   )
   AND c.terminal_reason IS NULL;
