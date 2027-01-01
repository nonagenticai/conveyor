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
- **The handover opens the sales path (#4769).** `opportunity.create` needs a handover, a typed `lead`
  row with an accountable seat, and the card field `qualified = true`. The campaign and go-to-market
  actions write these for the cards they create. For a `crm_lead` card without a `lead` row, such as
  a website prospect, `lead.handover` and `sdr.handover` write them in the handover's own
  transaction. The accountable seat is the owner the handover names; no other seat is ever chosen. A
  card that is still of type `lead` gets no `lead` row: qualify it again, then repeat the handover.
- **Handover (`lead.handover`)** requires a qualification in the `qualified` band, current
  `consent_to_contact = true`, and an address not on `email_suppression` (re-checked at handover).
  The owner must be an active tenant member (`422 owner_not_member` otherwise). The first handover
  writes one immutable `lead_handover` row (unique per tenant + card), merges handover fields into
  the card meta, adds an evidence comment and appends a `card.updated` event in one transaction.
  A repeat call returns the existing record with `deduplicated: true` and writes nothing. One
  exception: a card handed over before #4769 has no `lead` row, and the repeat adds it, with the
  recorded owner as its seat. Consent, suppression, that owner's membership and the latest
  qualification are then checked again, and the repeat is refused when one of them fails
  (`409 lead_consent_required`, `409 lead_suppressed`, `422 owner_not_member`,
  `409 lead_unqualified`).
  `lead.handover_get` and `lead.handover_list` read the records.
  Without a `qualification_id` the latest qualification decides, so a later unqualified result is
  refused `409 lead_unqualified`. With a `qualification_id` that row alone decides: an earlier
  qualified row of the same card is accepted, whatever came after it. A card already handed over
  returns its record in either case. #4654 did not change any of this.
- **Boundary:** manual sales handover only. No outbound email, no conversational SDR, no pricing,
  proposals or contracts, no external CRM sync and no external transport. Consent is recorded at
  `lead.capture` (`consent_to_contact`, default false) or read from `crm_lead` custom fields;
  suppression uses the same normalised address as `email.send`.
- **Where the email address is kept.** In the card's `meta`, `lead_capture`, `lead_qualification`,
  `lead_handover` and the handover's card comment, and since #4769 in `lead.email`. Not in a card
  field and not in `opportunity`. When the visitor gave no name, the address is also the card's name
  and so the lead's name. Change events, webhook jobs and stored replies hold it too, until the
  scheduled clean-up of old rows (`crates/store/src/prune.rs`).
  **Removal:** the two erasures that exist, a dismissal and the 90-day expiry, work on a held
  enquiry. That one has no card yet, so it never has a `lead` row either. Once an enquiry is a card,
  nothing erases its address from `meta`, `lead_capture`, `lead_qualification`, `lead_handover` or
  `lead`; a person can only delete the comment or rename the card. A suppressed address stays stored
  and is refused for sending.
- **The card decides who may be contacted, and where (#4769).** The `lead` row and the qualification
  are copies from an earlier moment. `sequence.enroll`, `sequence.run_step`, `messages.send` (for a
  lead card) and `content.newsletter_send` therefore share one check,
  `store::lead_handover::lead_contact_tx`:
  - **Consent** needs a yes on the card and no "no" anywhere: the card's `meta`, its
    `consent_to_contact` field, the `lead` row and the latest qualification. So setting the field to
    false withdraws consent, for website, campaign, go-to-market and hand-made leads alike.
    After a qualification that recorded no consent, a new qualification is needed besides the yes.
    A `lead` row that was created without consent cannot be changed by any action.
  - **Address** is the card's: its `email` field when it has one, also a blank one, and otherwise the
    captured address. A field named `address` may be a postal address: it counts only on a card
    that has no captured address and no `email` value.
    A sequence step goes to the address of that moment, not to the one enrolled;
    a suppression of either stops it. The newsletter needs a qualification or `lead` row that
    names the address, so after a change the lead is qualified again first.
  - A website lead's card has the two fields after its board's first handover or campaign lead.
    Clearing or deleting a field removes what it said; the captured consent and address then count
    again. Each card is judged by itself: to stop all mail to a person, suppress the address.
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

  @verify=LEADOPP.1
  Scenario: from the website form to an opportunity
    Given a website form that was captured and qualified
    When it is handed over to an active member and opportunity.create runs on its card
    Then one opportunity exists, owned by that member, with the prospect's source and one typed lead

  @verify=LEADOPP.2
  Scenario: a conversation's handover opens the same path
    Given a captured prospect qualified in a conversation
    When sdr.handover runs and then opportunity.create
    Then the opportunity exists with one typed lead for the handover's owner

  @verify=LEADOPP.3
  Scenario: a refused handover writes no lead
    Given prospects that are unqualified, without consent, suppressed or paired with an owner who is not an active member
    When each is handed over and an opportunity is then requested
    Then each handover is refused by name, no lead row or card field exists, and the opportunity is refused

  @verify=LEADOPP.4
  Scenario: repeated and simultaneous handovers write one lead
    Given a qualified prospect
    When it is handed over twice at once and then again with another owner
    Then one handover and one unchanged lead row exist

  @verify=LEADOPP.5
  Scenario: a card handed over before this change is completed by a repeat
    Given a handed-over CRM lead without a lead row
    When the handover is repeated with a suppressed address, with a recorded owner who left, and then with neither
    Then the first two are refused by name without a row, and the third adds the row for the recorded owner

  @verify=LEADOPP.6
  Scenario: tenants are isolated on the sales path
    Given a handed-over prospect in one tenant
    When another tenant hands it over or requests an opportunity for it
    Then both answer not found and no row changes in either tenant

  @verify=LEADOPP.7
  Scenario: a dismissed or expired enquiry leaves no address in the CRM
    Given held enquiries of which one is dismissed, one expires and one is released, qualified and handed over
    When the three are finished
    Then no lead, opportunity, card or card field carries the first two addresses, and the released one is in its lead row and in no card field

  @verify=LEADOPP.8
  Scenario: the card wins over the typed lead
    Given a website lead, a campaign lead and a hand-made lead, each with a typed lead and enrolled in a sequence
    When consent is set to false on the card, and later back to true with a new email address
    Then the withdrawal refuses the step, a new enrollment and a message, and the next step goes only to the new address

  @verify=LEADOPP.9
  Scenario: the newsletter follows the card
    Given two handed-over leads with consent
    When consent or the address changes on one card, or a later qualification records no consent
    Then the newsletter is refused with consent_required until the change is undone

  @verify=LEADOPP.10
  Scenario: a first handover and a lead intake on one board
    Given a board without lead fields
    When a handover and a lead intake run at the same time
    Then both succeed and each has its typed lead

  @verify=LEADOPP.11
  Scenario: a late typed lead follows the latest qualification
    Given a handed-over lead without a lead row that scored unqualified since
    When the handover is repeated, before and after it is qualified again
    Then the first is refused as unqualified without a row, and the second adds the row

  @verify=LEADOPP.12
  Scenario: an address field is not an email field
    Given a captured lead on a board with its own address field, and a hand-made lead with only that field
    When the field holds a postal address or another email address
    Then the captured lead keeps its captured address, and the hand-made lead uses the field

  @verify=LEADOPP.13
  Scenario: a no in one place alone
    Given two handed-over leads whose cards say yes
    When only the lead row of one, or only the latest qualification of the other, says no
    Then a sequence step, an enrollment and a message are refused for both

  @verify=LEADOPP.14
  Scenario: a withdrawal on a go-to-market lead
    Given a go-to-market lead enrolled in a sequence
    When consent is set to false on its card, and later back to true
    Then the step and a message are refused first and accepted afterwards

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
- `crates/actions/tests/website_prospects.rs::a_handed_over_prospect_becomes_a_sales_opportunity` — LEADOPP.1
- `crates/actions/tests/website_prospects.rs::a_conversation_handover_opens_the_same_sales_path` — LEADOPP.2
- `crates/actions/tests/website_prospects.rs::a_refused_handover_leaves_no_typed_lead` — LEADOPP.3
- `crates/actions/tests/website_prospects.rs::repeated_and_concurrent_handovers_write_one_typed_lead` — LEADOPP.4
- `crates/actions/tests/website_prospects.rs::a_repeat_completes_a_handover_made_before_the_typed_lead` — LEADOPP.5
- `crates/actions/tests/website_prospects.rs::another_tenant_cannot_hand_over_or_open_an_opportunity` — LEADOPP.6
- `crates/actions/tests/website_prospects.rs::a_removed_enquiry_leaves_no_address_in_the_crm` — LEADOPP.7
- `crates/actions/tests/sequences.rs::a_withdrawal_or_new_address_on_the_card_wins_over_the_typed_lead` — LEADOPP.8
- `crates/actions/tests/content_newsletter.rs::a_withdrawal_or_new_address_on_the_card_stops_the_newsletter` — LEADOPP.9
- `crates/actions/tests/website_prospects.rs::a_first_handover_and_a_lead_intake_on_one_board_both_succeed` — LEADOPP.10
- `crates/actions/tests/website_prospects.rs::a_late_typed_lead_follows_the_latest_qualification` — LEADOPP.11
- `crates/actions/tests/sequences.rs::an_address_field_never_replaces_a_captured_address` — LEADOPP.12
- `crates/actions/tests/sequences.rs::a_no_in_the_lead_row_or_the_latest_qualification_alone_is_enough` — LEADOPP.13
- `crates/actions/tests/gtm.rs::a_withdrawal_on_a_gtm_lead_stops_contact` — LEADOPP.14

## Status and evidence

- Unit issue: #2916.
- Code, migration, tests and generated artefacts are on the issue branch; the exact-head gate
  evidence is recorded in the issue's Definition of done table and the PR body.
- Post-merge live proof: deployment-gated — capture a consented lead, qualify it, hand it over to
  an active tenant owner and read it back via `lead.handover_get`; prove an unconsented or
  suppressed lead is refused. Recorded in the issue comment once the merged image is live.
