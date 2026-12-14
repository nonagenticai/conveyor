-- 0193_book_followup.sql — `card.start_at`: the instant before which a card is not yet due to
-- act, replacing the daily send-interview-emails cron with a card-driven 40-day step (#2377 U2).
--
-- Expand-only: one nullable column and one partial index. A card with no `start_at` is unchanged
-- (every existing card has NULL). `cards.move` refuses a move while `now() < start_at`, and the
-- follow-up step reads `start_at <= now()` on the card itself — there is no schedule table or
-- cron row for it.

ALTER TABLE card ADD COLUMN start_at timestamptz;

CREATE INDEX card_start_at_idx
    ON card (tenant_id, start_at)
    WHERE start_at IS NOT NULL;
