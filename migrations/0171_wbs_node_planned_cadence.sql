-- 0170_wbs_node_planned_cadence.sql — a planned item records the cadence that planned it
-- (SPEC_V2 §8.3; rework finding GAP-2090-11, v1-p82-5; conveyor#2090 LIFE.12).
--
-- A later PI must not re-select an item an earlier PI already planned. The materialiser records
-- the planning cadence on the row, so the backlog predicate can exclude it even after the card
-- link is dropped. The FK is composite on (tenant_id, id): referential checks bypass RLS, so the
-- tenant must be part of the reference (CONTRACT §2), which needs the pair to be unique.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE programme_cadence
    ADD CONSTRAINT programme_cadence_tenant_id_key UNIQUE (tenant_id, id);

ALTER TABLE wbs_node
    ADD COLUMN planned_cadence_id uuid;

ALTER TABLE wbs_node
    ADD CONSTRAINT wbs_node_planned_cadence_fk
    FOREIGN KEY (tenant_id, planned_cadence_id)
    REFERENCES programme_cadence (tenant_id, id);

CREATE INDEX wbs_node_planned_cadence_idx
    ON wbs_node (tenant_id, planned_cadence_id)
    WHERE planned_cadence_id IS NOT NULL;
