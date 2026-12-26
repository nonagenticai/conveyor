-- 0331_tranche_reopen.sql — conveyor#3728: the governed `tranches.reopen` authorisation link.
--
-- Expand only: one nullable column on `programme_tranche` naming the approved `tranche.reopen`
-- gate that re-authorised the tranche (`to_state = 'authorised'`). The normal review path still
-- records `authorisation_review_id`; a reopen records the approval instead, so the tranche-start
-- guard can accept either a `continue` review link or this gate link without weakening the rule
-- for ordinary authorisation. Forward only: never edit after this slice closes
-- (migrations/README.md). Renumbered from 0290 to 0329 over the research lane's 0290-0328 at the
-- 2026-12-26 batch-3 merge, then to 0331 over main's 0329_turn_client_key at the
-- 2026-12-26 origin/main merge.

ALTER TABLE programme_tranche
    ADD COLUMN authorisation_approval_id uuid REFERENCES approval (id) ON DELETE SET NULL;
