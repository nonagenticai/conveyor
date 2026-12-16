-- 0205_architecture_contract_metadata.sql — AS-06.3 contract request metadata (conveyor#2719).
--
-- A contract request carries the metadata the AS-06.3 acceptance criterion requires:
-- `purpose`, `scope` and `review_date`. The columns are nullable for rows that predate the
-- requirement (expand-only); new requests must supply all three and are refused 422 without
-- them.
ALTER TABLE architecture_contract
    ADD COLUMN purpose text,
    ADD COLUMN scope text,
    ADD COLUMN review_date date;
