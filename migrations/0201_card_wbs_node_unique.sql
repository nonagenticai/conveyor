-- 0201_card_wbs_node_unique.sql — conveyor#2689: one card per WBS node.
--
-- The PI materialiser writes `card.wbs_node_id` with the deliverable it drafts, so a partial
-- unique index makes a second card for the same deliverable impossible even if a future
-- writer forgets the row lock. Existing rows carry NULL (the column was never populated), so
-- the index is expand-only and refuses no old row.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE UNIQUE INDEX card_tenant_wbs_node_unique_idx
    ON card (tenant_id, wbs_node_id)
    WHERE wbs_node_id IS NOT NULL;
