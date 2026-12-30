# Limits on inbound website enquiries

**Issue:** #4595 · **Code:** `crates/actions/src/lead.rs`, `crates/actions/src/lead_held.rs` ·
**Schema:** `migrations/0339_lead_held_enquiry.sql` · **Screen:** Sales (`/sales`)

A limit decides what an enquiry *triggers*, never whether it is recorded. The one exception is the
ceiling that protects the database, and there the sender is told that nothing was recorded.

## What happens to an enquiry

| Enquiry | Result |
|---|---|
| First from an address | A lead card in the intake lane, with its event and webhooks |
| Identical content again within 24 hours | Nothing new; the first record is returned |
| Different content from the same address within 24 hours | Added to the same lead as a comment |
| Over a soft limit | Held for review: no card, comment, event, webhook or process run |
| Over a soft limit, and the held list is full | Refused with `429 enquiry_not_recorded` |
| Message over 10,000 characters, name over 200, or details over 16 KiB | Refused with `422`, naming the field |

A repeat goes to the newest lead from that address that is not archived and is on the board the
caller named, if it named one. Otherwise a new lead is made.

## The limits

| Limit | Default | Where it is set | Why |
|---|---|---|---|
| Per address, 24 hours | 5 | `lead_intake.per_address_daily` | A correction and a few additions are normal. The address is not verified, so going over it never refuses: someone else may be using it |
| Per source, 24 hours | 100 | `lead_intake.per_source_daily` | About what one person can triage in a day |
| Per tenant, 24 hours | 200 | `lead_intake.per_tenant_daily` | The source name comes from the caller, so a new name must not reset the protection |
| Held and undecided, per source | 1,000 | constant | One flooded form cannot block the others |
| Held and undecided, per tenant | 2,500 | constant | Bounds the table: about 140 MB if every enquiry is the maximum size |

The three soft limits are tenant settings (`tenants.update_settings`, key `lead_intake`), each from
1 to 1,000. A missing or invalid value uses the default. Raise `per_source_daily` before a campaign.
`tenants.update_settings` replaces the whole settings document, so send the other keys too.

## Reviewing held enquiries

The Sales screen lists them, oldest first, with **Release** and **Dismiss**. The same is available
as `lead.held_list` and `lead.held_decide`. Only a person can decide.

- **Release** makes the enquiry a normal lead, with the time it was received in `received_at`. It
  does not count towards the day's limits.
- **Dismiss** erases the address and the content. The row keeps the source, the reason, who decided
  and when. It cannot be undone.

Nothing held is deleted automatically.

## What a website connector must do

- Set `source` itself; never take it from the visitor.
- Show the sender "received" for any success. When the reply has no `card_id` the enquiry is
  recorded but not yet a lead; do not tell the sender it is held.
- Show the `enquiry_not_recorded` text as it is. It names no limit.
- Put a per-visitor check (for example a challenge page) in front of the form. The server sees no
  visitor identity, so on its own it cannot tell one hostile sender with many addresses from many
  real people. Such a sender can still fill the held list, after which enquiries over a soft limit
  are refused until a person clears it.

Enquiries created with `cards.create`, as the connector in #2125 does today, pass none of these
limits.
