-- 0341_requirement_type.sql — every requirement states what it is.
--
-- SPEC_V2 §8.1: the Requirements Catalog types every requirement as
-- `condition | constraint | assumption | delta`. The column is nullable because no document says
-- which type an existing requirement has: those rows stay NULL ("not classified") until somebody
-- classifies them, and this migration guesses none. A new requirement without a type is refused
-- by `store::governance::insert_asset_tx`, not by a constraint here: the prior release writes
-- requirements without this column, and its writes must keep working after a rollback
-- (migrations/README.md, expand/contract).
ALTER TABLE governed_asset
    ADD COLUMN requirement_type text,
    ADD CONSTRAINT ck_governed_asset_requirement_type CHECK (
        requirement_type IS NULL
        OR (kind = 'requirement'
            AND requirement_type IN ('condition', 'constraint', 'assumption', 'delta'))
    );

COMMENT ON COLUMN governed_asset.requirement_type IS
    'What the requirement states: condition, constraint, assumption or delta. NULL on every other kind and on a requirement stored before 0341 that has not been classified.';
