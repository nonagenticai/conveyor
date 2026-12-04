-- #1389 P4 / v1-s03-2 (§6): the plan and `crates/domain/src/board.rs`'s module doc state that
-- `archived_at` excludes a card from every hot index. The two board scans carry the predicate;
-- `card_assignee_lease_idx` and `card_tsv_idx` were created without it. Redefine both so the
-- claim is true of the schema, including the lease sweep and text search.
DROP INDEX IF EXISTS card_assignee_lease_idx;
CREATE INDEX card_assignee_lease_idx
    ON card (tenant_id, assignee_id, lease_expires_at)
    WHERE assignee_id IS NOT NULL AND archived_at IS NULL;

DROP INDEX IF EXISTS card_tsv_idx;
CREATE INDEX card_tsv_idx ON card USING gin (tsv) WHERE archived_at IS NULL;
