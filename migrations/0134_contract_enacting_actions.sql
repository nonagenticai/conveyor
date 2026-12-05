-- 0134 — a contract declares the architecture.* actions it enacts.
--
-- conveyor#1575 P3: a contract is the vocabulary of the actions it enacts. The declaration is
-- authored in the contract body (`enacting_actions`) and projected into this typed column at
-- request time; `architecture.contracts_approve` refuses an empty set and any action that is not
-- a registered `architecture.*` action.
--
-- Expand-only: a new column with a default, so the prior release reads and writes unchanged.
ALTER TABLE architecture_contract
    ADD COLUMN enacting_actions text[] NOT NULL DEFAULT '{}';
