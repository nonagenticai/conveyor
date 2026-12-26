-- 0332_portfolio_recommendation_truth.sql — portfolio recommendation evidence truth (#3770).
--
-- Expand-only: four nullable columns on `portfolio_recommendation` record the evidence
-- fingerprint and computed time an emission was based on, and the principal and time of an
-- acceptance. Existing rows keep NULL so the prior release (which neither reads nor writes
-- these columns) still inserts and updates rows unchanged; the accepting action handles a
-- NULL fingerprint explicitly by recomputing and storing it once before accepting.

ALTER TABLE portfolio_recommendation
    ADD COLUMN evidence_fingerprint text,
    ADD COLUMN computed_at timestamptz,
    ADD COLUMN accepted_by uuid,
    ADD COLUMN accepted_at timestamptz;

ALTER TABLE portfolio_recommendation
    ADD CONSTRAINT portfolio_recommendation_accepted_by_fk
        FOREIGN KEY (accepted_by) REFERENCES app_user (id);
