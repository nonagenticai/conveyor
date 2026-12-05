-- 0134_register_msp_depth.sql — #1590 (T10, MSP/TOGAF deepening U1): the risk and issue
-- register entries carry the 2016 workshop guide's assurance fields.
--
-- The guide's "Risks and issues" section asks each risk entry to record probability and impact
-- before AND after response, proximity, the expected value, the response category and the
-- residual risk once a response is implemented. Each issue entry records the dates raised and
-- resolved, who raised it, severity, category, the change-control reference, the resolution and
-- the lessons learned. #1498 completed the DATA on the columns 0044/0088 already had; this
-- migration adds the fields those columns cannot express.
--
-- Every column is nullable so every existing row (including the #1498 risk data) stays valid;
-- the `registers` action validates the vocabularies and pairings first, and the CHECKs here are
-- the second lock. Severity is deliberately not constrained here: legacy rows carry free text,
-- and the guide's four levels are enforced at the action for new/supplied values.
--
-- Forward only: additive columns and CHECKs; no existing row is rewritten.

ALTER TABLE project_register_item
    ADD COLUMN probability_after   text,
    ADD COLUMN impact_after        int CHECK (impact_after IS NULL OR impact_after >= 0),
    ADD COLUMN proximity_on        date,
    ADD COLUMN expected_value      numeric(14, 2)
        CHECK (expected_value IS NULL OR expected_value >= 0),
    ADD COLUMN response_category   text
        CHECK (response_category IS NULL OR response_category IN
               ('avoid', 'reduce', 'transfer', 'accept', 'exploit', 'enhance', 'share')),
    ADD COLUMN residual_note       text,
    ADD COLUMN action_owner_job_id uuid REFERENCES job_catalogue (id),
    ADD COLUMN raised_on           date,
    ADD COLUMN resolved_on         date,
    ADD COLUMN raised_by_job_id    uuid REFERENCES job_catalogue (id),
    ADD COLUMN category            text
        CHECK (category IS NULL OR category IN ('change_request', 'issue', 'question')),
    ADD COLUMN change_item_id      uuid REFERENCES project_register_item (id),
    ADD COLUMN resolution          text,
    ADD COLUMN lessons             text,
    ADD CONSTRAINT project_register_item_issue_dates CHECK (
        raised_on IS NULL OR resolved_on IS NULL OR resolved_on >= raised_on
    );

-- The RLS policy and the table-level grants already cover new columns: this migration adds no
-- table and changes no privilege.
