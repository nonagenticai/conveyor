# M4 acceptance — a qualified lead becomes one evidence-backed handover record

Source: `docs/plans/merqi/M0/briefs/M4-marketing-capability.md` (M4.3) and
`docs/plans/merqi/V2-ROADMAP.md` Wave D D4 / ruling 26.

## Design

- **Qualification (`lead.qualify`)** takes a lead or `crm_lead` card and weighted criteria
  (`key`, `weight` 1–100, `passed`, non-empty `evidence`). At least one criterion, unique non-blank
  keys, threshold 0–100 (default 60). The score is deterministic:
  `floor(100 * sum(weight where passed) / sum(weight))`. The band is `qualified` iff
  `score >= threshold`, otherwise `unqualified`. Each call appends one `lead_qualification` row
  snapshotting the score, threshold, band, criteria, evidence, normalised address, source and
  consent state. A suppressed address is refused `409 lead_suppressed` with no row.
  `lead.qualification_get` returns the latest qualification for a card.
- **A qualified prospect becomes a CRM lead (#4654).** When the band is `qualified` and the card is
  of type `lead`, the same card becomes a `crm_lead` in the transaction that writes the
  qualification row, with one `card.updated` event (and its webhooks) that shows the type before and
  after. Its id, board, lane, name, message, meta and capture record stay as they are; its version
  goes up by one. An unqualified result changes nothing on the card. A repeat adds a qualification
  row but no second conversion or event, and a later unqualified result leaves the card a
  `crm_lead`. `sdr.qualify` does the same. Cards qualified before this change stay `lead` until they
  are qualified again.
- **Not yet a sales opportunity.** `opportunity.create` still needs a handover and a typed `lead` row
  with an accountable seat and `qualified = true`. Only the campaign and go-to-market actions write
  that row, for the card they create. No action adds it to an existing card, so a prospect from the
  website cannot be opened as an opportunity yet, even after its handover.
- **Handover (`lead.handover`)** requires a qualification in the `qualified` band, current
  `consent_to_contact = true`, and an address not on `email_suppression` (re-checked at handover).
  The owner must be an active tenant member (`422 owner_not_member` otherwise). The first handover
  writes one immutable `lead_handover` row (unique per tenant + card), merges handover fields into
  the card meta, adds an evidence comment and appends a `card.updated` event in one transaction.
  A repeat call returns the existing record with `deduplicated: true` and writes nothing.
  `lead.handover_get` and `lead.handover_list` read the records.
  Without a `qualification_id` the latest qualification decides, so a later unqualified result is
  refused `409 lead_unqualified`. With a `qualification_id` that row alone decides: an earlier
  qualified row of the same card is accepted, whatever came after it. A card already handed over
  returns its record in either case. #4654 did not change any of this.
- **Boundary:** manual sales handover only. No outbound email, no conversational SDR, no pricing,
  proposals or contracts, no external CRM sync and no external transport. Consent is recorded at
  `lead.capture` (`consent_to_contact`, default false) or read from `crm_lead` custom fields;
  suppression uses the same normalised address as `email.send`.
- **Schema:** migration `0212_lead_qualification_handover.sql` adds both tables with RLS ENABLE +
  FORCE and `tenant_isolation` policies; `scripts/grants-runtime.sql` revokes UPDATE/DELETE so both
  are append-only for `conveyor_runtime`; `crates/store/src/migrate.rs` records the ledger entry.

## Acceptance — Gherkin

```gherkin
Feature: a qualified lead becomes one evidence-backed handover record

  @verify=LEAD-QUAL.1
  Scenario: qualification scores weighted criteria and returns score, band and evidence
    Given a lead card captured with an address and a source
    When lead.qualify runs with weighted criteria and a threshold
    Then the score is the weighted percentage of passed weight
    And the band is qualified iff the score meets the threshold
    And one lead_qualification row snapshots the criteria and evidence

  @verify=LEAD-QUAL.2
  Scenario: qualification refuses an invalid rule and writes no row
    Given a lead card
    When lead.qualify runs with empty criteria, a duplicate key, a zero weight, missing evidence or an out-of-range threshold
    Then the action is refused with 422
    And no lead_qualification row is written

  @verify=LEAD-QUAL.3
  Scenario: qualification refuses a suppressed address and writes no row
    Given a lead card whose normalised address is in email_suppression
    When lead.qualify runs
    Then the action is refused with 409 lead_suppressed
    And no lead_qualification row is written

  @verify=WP.WEBSITE-PROSPECTS.2
  Scenario: a prospect is qualified into a CRM lead
    Given a recorded prospect
    When the owner qualifies the prospect
    Then a CRM lead carries the prospect and its qualification outcome

  @verify=LEAD-HAND.1
  Scenario: a qualified consented lead becomes exactly one handover record with card evidence
    Given a qualified lead with consent_to_contact true and an active owner
    When lead.handover runs
    Then one lead_handover row carries the score, band, evidence, source, address and owner
    And the card meta and a card comment name the score, evidence, source and owner

  @verify=LEAD-HAND.2
  Scenario: handover refusals leave no rows and no card change
    Given a lead that is unqualified, unconsented, suppressed or paired with a non-member owner
    When lead.handover runs for each case
    Then each call is refused with the named 409 or 422 error
    And zero lead_handover rows exist and the card is unchanged

  @verify=LEAD-HAND.3
  Scenario: a repeat handover returns the existing record
    Given a lead already handed over
    When lead.handover runs again for the same card
    Then the existing handover is returned with deduplicated true
    And no second row or card mutation is written

  @verify=LEAD-HAND.4
  Scenario: handover makes no outbound send
    Given a qualified consented lead
    When lead.handover runs
    Then no email send or message row is written

  @verify=LEAD-HAND.5
  Scenario: two tenants are isolated for qualification and handover
    Given tenant A and tenant C each have a lead card
    When tenant A tries to qualify, hand over or read tenant C's card, qualification or handover
    Then each attempt is refused or returns not found
    And tenant C's rows are unchanged

  @verify=LEAD-HAND.6
  Scenario: lead.capture records consent and defaults false
    Given a capture call with consent_to_contact true and one without the field
    When lead.capture runs for each
    Then the first card meta records consent_to_contact true
    And the second card meta records consent_to_contact false
```

## Verify lines

- `crates/actions/tests/lead_qualification_handover.rs::qualification_scores_weighted_criteria` — LEAD-QUAL.1
- `crates/actions/tests/lead_qualification_handover.rs::qualification_refuses_invalid_rule` — LEAD-QUAL.2
- `crates/actions/tests/lead_qualification_handover.rs::qualification_refuses_suppressed_address` — LEAD-QUAL.3
- `crates/actions/tests/website_prospects.rs::a_qualified_prospect_is_a_crm_lead_with_its_outcome` — WP.WEBSITE-PROSPECTS.2
- `crates/actions/tests/lead_qualification_handover.rs::handover_writes_one_record_and_card_evidence` — LEAD-HAND.1
- `crates/actions/tests/lead_qualification_handover.rs::handover_refusals_leave_no_rows_or_card_change` — LEAD-HAND.2
- `crates/actions/tests/lead_qualification_handover.rs::handover_is_idempotent` — LEAD-HAND.3
- `crates/actions/tests/lead_qualification_handover.rs::handover_makes_no_outbound_send` — LEAD-HAND.4
- `crates/actions/tests/lead_qualification_handover.rs::lead_handover_is_tenant_isolated` — LEAD-HAND.5
- `crates/actions/tests/lead_qualification_handover.rs::capture_records_consent` — LEAD-HAND.6

## Status and evidence

- Unit issue: #2916.
- Code, migration, tests and generated artefacts are on the issue branch; the exact-head gate
  evidence is recorded in the issue's Definition of done table and the PR body.
- Post-merge live proof: deployment-gated — capture a consented lead, qualify it, hand it over to
  an active tenant owner and read it back via `lead.handover_get`; prove an unconsented or
  suppressed lead is refused. Recorded in the issue comment once the merged image is live.
