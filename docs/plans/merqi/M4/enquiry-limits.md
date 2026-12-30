# Limits on inbound website enquiries

**Issue:** #4595 · **Code:** `crates/actions/src/lead.rs`, `crates/actions/src/lead_held.rs` ·
**Schema:** `migrations/0339_lead_held_enquiry.sql` · **Screen:** Sales (`/sales`)

A daily limit decides what an enquiry *triggers*, not whether it is recorded. Two cases are still
refused, and the sender is told: the review list is full, or a field is too large.

## What happens to an enquiry

| Enquiry | Result |
|---|---|
| New content, under the limits | Its own lead card in the intake lane, with its event and webhooks |
| Identical content again within 24 hours | Nothing new; the first reference is returned. For a released enquiry the 24 hours start at its release, not at receipt |
| Over a daily limit | Held for review: no card, event, webhook or process run |
| Over a daily limit, and the review list is full | Refused with `429 enquiry_not_recorded`; nothing is stored |
| Message over 10,000 characters, name over 200, or details over 16 KiB | Refused with `422`, naming the field |

**Two enquiries are never merged.** Anyone can type anyone's address, so an address does not show
that two enquiries come from one person. If they were merged, a stranger who writes first with a
false name could bury the real person's message in a card nobody reads again. Instead each enquiry
has its own card and its own `card.created` event, and the card's `earlier_lead_card_id` names the
newest earlier card from that address. A person decides whether they belong together.

A name is one line: line breaks and control characters become a space, so a name cannot imitate
another field.

## The limits

| Limit | Default | Where it is set | Why |
|---|---|---|---|
| Per address, 24 hours | 5 | `lead_intake.per_address_daily` | Room for a correction and a few additions. Over it the enquiry is held, because someone else may be using the address |
| Per source, 24 hours | 100 | `lead_intake.per_source_daily` | Five times the old limit. An estimate, not a measurement: no enquiry volume or review time has been measured |
| Per tenant, 24 hours | 200 | `lead_intake.per_tenant_daily` | The source name comes from the caller, so a new name must not reset the protection |
| Held and undecided, per source | 1,000 | constant | One flooded form cannot take the whole review list |
| Held and undecided, per tenant | 2,500 | constant | Bounds this table: about 140 MB if every enquiry has the maximum size |

The three daily limits are tenant settings (`tenants.update_settings`, key `lead_intake`), each a
whole number from 1 to 1,000. A wrong value or an unknown name is refused when it is saved; a wrong
value stored earlier is read as the default. `tenants.update_settings` replaces the whole settings
document, so send the other keys too. Raise `per_source_daily` before a campaign.

All three defaults are estimates. The Sales screen shows the numbers in force and says so.

## Reviewing held enquiries

The Sales screen lists them 50 at a time, oldest or newest first, with a selection that is released
or dismissed together. After a flood, newest first and the next page reach the real enquiries.
The actions are `lead.held_list` and `lead.held_decide` (1 to 50 ids).

- **Release** makes the enquiry a normal lead, with the time it was received in `received_at`. It
  does not count towards the day's limits.
- **Dismiss** erases the address, name, message and details from the held row and from every stored
  reply, in one transaction. The row keeps the source, the reason, who decided and when. It cannot
  be undone. It does not reach a database backup, or a copilot answer that already quoted the text.
- An enquiry that was already decided keeps its first decision and does not stop the others.

**Who can decide.** A held message is a stranger's text and may be written to steer a model.

| Caller | Read the list | Decide |
|---|---|---|
| A signed-in person on the screen or the API | yes | yes |
| The copilot, for the person chatting | yes | no: it opens a proposal, and the decision runs only after approval |
| A machine channel (MCP and other connectors), whatever is granted | no | no |
| An unattended run | no | no |

Who may approve a copilot proposal follows the tenant's approval rules; this change does not
restrict it further.

**Stored copies.** `lead.capture` and `lead.held_decide` reply with ids only. `lead.held_list` does
carry the text, so it always answers directly (never through a stored asynchronous reply), and each
decision deletes the tenant's stored replies of that list.

**Retention.** An undecided enquiry, with its personal data, is kept without a time limit until
#4618 lands; the Sales screen says so. Owner decision, 2026-12-30: delete it automatically after 90
days, with a notice in conveyor from day 60. #4618 builds that.

## What the sender's website learns

`lead.capture` answers `201` with one field, `capture_id`, for a new lead, a held enquiry and an
identical resend alike. It does not name a card, a limit or an earlier enquiry. Two narrow signals
remain:

- the same reference comes back to someone who sends exactly the same content again. It is a one-way
  hash that holds no time, so it does not show whether an earlier enquiry exists;
- while the review list is full, an address over its own daily limit is refused while a new address
  may still be recorded.

## What a website connector must do

- Set `source` itself; never take it from the visitor.
- Show the sender "received" for any success, and the `enquiry_not_recorded` text as it is.
- Keep only `capture_id` from the reply. It is not the id in the review list; for a lead, the
  `card.created` event carries the same value. There is no card id to add notes, fields or links to: send
  everything, such as the conversation id and company, in the one call (`message`, `meta`).

**#2125 depends on this.** The website capture connector must call `lead.capture`. Its code today
creates cards with `cards.create`, so it passes none of these limits:
`nonagenticai_mcp_server/src/builtin/carebus/capture.rs`, lines 469 (linked contact and company),
525 (the lead) and 1193 (chat handover), read at `8b183ee322`.

## Known limit and possible follow-up

The server sees no visitor identity. One hostile sender with many addresses can still fill the
review list, after which every enquiry over a daily limit is refused until a person clears it. A
per-visitor check in front of the form, for example a challenge page, would close that. It is not
part of this change. The trigger to build it: the review list fills up, or repeatedly holds
enquiries from many different addresses that people dismiss.
