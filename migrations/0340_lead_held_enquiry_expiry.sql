-- 0340_lead_held_enquiry_expiry.sql — undecided held enquiries expire after 90 days (#4618).
--
-- `expired` marks a row whose address and content the `lead.held.sweep` job erased, so an
-- automatic deletion is never mistaken for a person's dismissal. `decided_at` is then the time of
-- deletion and `decided_by` is empty; `lead_held_enquiry_content_check` already demands an erased
-- row for every status other than `held`. The constraint only widens, so the previous release
-- keeps reading and writing the table.

ALTER TABLE lead_held_enquiry
    DROP CONSTRAINT lead_held_enquiry_status_check,
    ADD CONSTRAINT lead_held_enquiry_status_check
        CHECK (status IN ('held', 'released', 'dismissed', 'expired'));
