-- 0132_tranche_review_document.sql — the review carries its published document (SPEC_V2 §8.3;
-- conveyor#1460, CR.2). Renumbered above conveyor#1495's 0131 at the integration merge.
--
-- The programme-manager procedure already says a review row without a `document_id` is
-- incomplete; the record had no column. The link is nullable because existing rows have no
-- document and a NOT NULL FK could not be backfilled honestly. New reviews are required to name
-- one by `tranches.review`'s input and handler.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE programme_tranche_review
    ADD COLUMN document_id uuid,
    ADD CONSTRAINT programme_tranche_review_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id);
