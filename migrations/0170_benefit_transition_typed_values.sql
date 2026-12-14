-- 0169_benefit_transition_typed_values.sql — a transition carries typed baseline and post
-- values (SPEC_V2 §8.3; rework finding v1-p83-2, P1; conveyor#2090 LIFE.2).
--
-- `benefit_measurement` (0089/0092) holds each reading as a numeric, but the transition record
-- itself carried only the *timestamps* of those readings. A realized claim could therefore cite
-- a transition whose measured values live nowhere on the record the claim is read from —
-- presence-only, one table up. These two columns are the transition's own typed copies, written
-- from the readings by `insert_benefit_measurement_tx` (and re-synced by `upsert_transition_tx`
-- when a reading predates the row). They are derived, never caller-supplied.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE benefit_transition
    ADD COLUMN baseline_value numeric,
    ADD COLUMN post_value numeric;
