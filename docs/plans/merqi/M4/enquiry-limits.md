# Limits on inbound website enquiries

**Issue:** #4595 · **Code:** `crates/actions/src/lead.rs`, `crates/actions/src/lead_held.rs` ·
**Schema:** `migrations/0340_lead_held_enquiry.sql`,
`migrations/0342_lead_held_enquiry_expiry.sql` · **Screen:** Sales (`/sales`)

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

A lead card that is qualified becomes a `crm_lead`: the same card, with its reference and message
(`acceptance/handover.md`). After its handover to a named owner it can become a sales opportunity.
The handover stores the address once more, in the typed `lead` row. The dismissal and the expiry below
only reach held enquiries. `lead.erase` erases a person whose enquiry became a card (#4773, see "Erasing
a person on request").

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
document, so send the other keys too.

**Before a campaign, raise both `per_source_daily` and `per_tenant_daily`.** The tenant limit counts
every source together, so above 200 a higher source limit alone changes nothing: the enquiries are
then held for the tenant limit.

All three defaults are estimates. The Sales screen shows the numbers in force and says so.

## Reviewing held enquiries

The Sales screen lists them 50 at a time, oldest or newest first, with a selection that is released
or dismissed together. After a flood, newest first and the next page reach the real enquiries.
The actions are `lead.held_list` and `lead.held_decide` (1 to 50 ids). Each row shows the message and
the extra fields the website sent in `meta`, as plain text, so an enquiry with only a phone number is
not empty.

**People are told that enquiries wait.** Within about five minutes of the first held enquiry,
everybody whose role may decide gets a notice in the console inbox with the number waiting and the
first deletion date, and no personal data. There is at most one a day per tenant, and only when an
enquiry was held since the last one. A second kind of notice announces deletion; see Retention. The
inbox button shows no unread mark, so a person sees a notice on opening the inbox.

- **Release** makes the enquiry a normal lead, with the time it was received in `received_at`. It
  does not count towards the day's limits.
- **Dismiss** erases the address, name, message and details from the held row and from every stored
  reply, in one transaction. The row keeps the source, the reason, who decided and when. It cannot
  be undone. It does not reach a database backup, or text the copilot already quoted: that stays in
  the copilot conversation, in a proposal made from it, and in the notice that asks for approval.
  The screen says so before it erases. Conveyor does not record which enquiry a quote came from, a
  proposal's exact input is stored encrypted, and a proposal is the record of what a person was
  asked to approve, so erasing by a text search would miss copies and damage that record.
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

**Retention.** Owner decision, 2026-12-30: an undecided enquiry is deleted automatically after 90
days of 24 hours from the time of receipt, announced from day 60 (#4618). The job `lead.held.sweep`
runs every five minutes and does both. **Automatic deletion is behind an off-by-default switch:**
`CONVEYOR_LEAD_RETENTION_APPLY`. Only a deliberately set truthy value (`1`, `true`, `yes` or `on`, trimmed, any case) turns it
on; unset, empty, `0`, `false`, `off` or anything else (including a misspelled value) leaves it
off.

- **While the switch is off (the default) nothing is deleted.** The sweep only counts and logs
  what it would delete (a count, never personal data: `lead: retention off, nothing deleted`) and
  does not erase any enquiry. The day-60 inbox notice and the Sales screen still report how many
  enquiries have waited the retention period, but they carry **no date** and say that nothing is
  deleted automatically; the "waiting" notice also drops its deletion sentence. The advisory
  notice is sent at most once a day per tenant and once for each enquiry that reaches day 60. It
  does not set `expiry_notice_at` and never authorises a deletion later.
- **While the switch is on,** the day-60 notice says how many enquiries will be deleted and the
  first date, and the Sales screen shows the same. Everybody whose role may decide gets the same
  in the inbox: at most once a day per tenant, and once for each enquiry.
- **Never without a dated notice, and never on the strength of an off-mode one.** An enquiry is
  deleted only 7 days or more after a notice that carried a date and set `expiry_notice_at`. One
  that is already older than 90 days when the job first runs, or after the worker stood still, is
  announced first and then kept for those 7 days. An enquiry that was only announced while the
  switch was off has no `expiry_notice_at`: the first run with the switch on sends it a new dated
  notice, deletes nothing on that run, and keeps it at least 7 days from that dated notice. The
  dates shown take all this into account.
- **When nobody can be told,** because no person who may decide has the web inbox open to them,
  nothing is deleted, however old, and the server log warns at every run. The enquiry then stays
  longer than 90 days until somebody can be told.
- **Deleted (switch on only):** the address, name, message, details and content fingerprint, and
  the stored replies of `lead.held_list`.
- **Kept:** the row with its source, reason, time of receipt, time of the notice and time of
  deletion, with the status `expired`, which tells it apart from a person's dismissal.
- **Not reached:** a database backup made earlier (see below), and text the copilot already quoted,
  as with a dismissal.
- **Not affected:** released enquiries, which are lead cards, and dismissed ones, already erased.

The switch is read by the server process (`CONVEYOR_LEAD_RETENTION_APPLY`) and reaches both the
worker sweep and the `lead.held_list` action. The web screen is a browser application with no
server environment: it shows the dated notice only when `expires_from` is present, and the
no-date notice otherwise, so switching the variable changes the screen without any other setting.

**Backups.** What is configured and what is measured are two things:

- *Configured*, read in the `gitops-production` repository at `acf8eaf382` on 2026-12-30:
  `scripts/host-configs/master/pg-dumpall-backup.sh` dumps the whole database cluster every night at
  02:40 UTC (`systemd/pg-dumpall-backup.timer` beside it) to three places and keeps the newest 3
  dumps in each (`RETENTION` defaults to 3). WAL archiving is off
  (`postgres/conf.d/main/90-wal-archiving.conf`), so there is no older point to restore to. When
  every run succeeds, erased text is therefore gone from the dumps after about 3 days.
- *The count is dumps, not days.* A place is pruned only after a new dump has arrived there, so
  while runs fail the old dumps stay.
- *Not measured:* which dumps exist on the three places today, whether the installed script and its
  settings equal the repository, and whether anyone made another copy by hand.

A restored dump brings back enquiries that were erased after it was made. The job erases them again
at its next run, or after a new notice if the dump is from before their notice. A dismissal made
after the dump is lost: that enquiry waits for a decision again.

**Erasing a person on request (#4773).**

1. An administrator, or an agent that holds administrator rights (`admin` or the synthetic
   `kata_executor` role) and a channel grant for the action, runs `lead.erasure_preview` with the id
   of the card or held enquiry. It shows what is erased, what stays and what cannot be reached, and
   a plan code. Open the listed cards: addresses are not verified, so they may belong to somebody
   else. A member, a viewer, an agent without administrator rights, a service account and an
   unattended run are refused; the action is also refused to a machine channel unless the tenant
   grants it.
2. Ask for an approval (`approvals.request` with gate and action `lead.erase` and its input). An agent
   that holds administrator rights may do steps 1 and 2; the approval request itself is not erased
   data and needs no person.
3. A second person approves it, signed in to the application. Nothing else counts: not an agent, a
   service account, a delegation, a rule, a meeting, the chat assistant, a chat channel or a policy.
   Nor does an account operated by an agent or a test count. Until #4616/#4717 land, the accounts
   known to be operated by agents or tests are the ones in `seed/agent_operated_accounts.json`
   (`conveyor-approver`, `conveyor-e2e`, `FR Test`); an account that cannot be shown to be a person
   (missing, inactive, or not registered `human`) is refused. The remaining gap is an account
   registered `human` that is operated by an agent or a test and is not yet on that list.
4. The administrator runs `lead.erase` with the plan code and the approval. All of it happens or
   nothing. `erasure_plan_changed` means that something was added since: start again. A registered
   or inactive account cannot run it either, even with an approved plan.
5. Read the receipt again later with `lead.erasure_preview`. It lists files and copies that are still
   open, and what a person must do elsewhere.

- **Kept:** sent proposals and contracts, quotes, acceptances, contracts and invoices, records of
  decisions, and the audit trail. An unsent draft proposal or contract has its `title` and
  `sent_to` erased. The receipt and its plan (`lead_erasure`, `lead_erasure_item`), the follow-up
  work state (`lead_erasure_followup`) and the keyed fingerprints
  (`erased_address_fingerprint`) hold ids, counts and times only and are kept: nothing prunes them,
  so a restored backup can be compared and the person stays suppressed; they leave only with the
  tenant. The stream cleanup matches entries naming an erased record id or a deleted event id; a
  dead-letter entry whose only personal data is an address, with no erased record id, is not
  matched.
- **Not contacted again:** the address is replaced by a fingerprint made with
  `CONVEYOR_ERASURE_FINGERPRINT_KEY`. Without that key nobody can be erased, and no mail is sent for a
  tenant that has fingerprints. To replace the key, put the new one first and keep the old one after
  a comma; the address is gone, so an old fingerprint cannot be made again.
- **After restoring a backup** the data of people erased since is back, and so is the right to
  contact them. Before the service opens again, compare the receipt copies in object storage
  (`tenant/<tenant>/lead-erasures/<receipt>.json`, ids and times only) with the table `lead_erasure`, and erase
  every `subject_id` that is missing there, each with a new approval.

**Rollback of #4618.** Its migration widens one constraint and adds one nullable column, so the
previous release can serve the same database (`backward_compatible: true`).

- The previous release does not know the job. Its worker marks each `lead.held.sweep` job as failed
  (`unknown job kind`), so switch that schedule off (`schedule.enabled`) in every tenant while the
  rollback lasts, and on again afterwards.
- Meanwhile nothing is deleted or announced, so enquiries can pass 90 days. After the new release
  returns they follow the rule above: first the notice, then 7 days.
- Erased text does not come back. Rows that are `expired` stay readable for the previous release,
  which treats them as already decided.

## What the sender's website learns

`lead.capture` answers `201` with one field, `capture_id`, for a new lead, a held enquiry and an
identical resend alike. It does not name a card, a limit or an earlier enquiry. The reference is a
one-way hash that holds no time. Identical content within 24 hours gets the same reference back.

The rest of the response is for the connector, not for the visitor: pass on only
`output.capture_id`.

**Staff can look the reference up.** The review list shows it, and a lead card has it in its
`lead_reference` field; the lead's `card.created` event carries it as `capture_id`. A released
enquiry keeps its reference. Two cases cannot be looked up: leads made before this change have no
reference, and a dismissed enquiry is no longer in the list.

## What a website connector must do

- Set `source` itself; never take it from the visitor.
- Show the sender "received" for a `201`, and the `enquiry_not_recorded` text as it is.
- Call `lead.capture` synchronously. A `202` means the call was accepted for later, not that the
  enquiry was received.
- Pass on only `output.capture_id`, never the rest of the response.
- Send everything, such as the conversation id and company, in the one call (`message`, `meta`).
  There is no card id to add notes, fields or links to.

**#2125 depends on this.** The website capture connector must call `lead.capture`. Its code today
creates cards with `cards.create`, so it passes none of these limits:
`nonagenticai_mcp_server/src/builtin/carebus/capture.rs`, lines 469 (linked contact and company),
525 (the lead) and 1193 (chat handover), read at `8b183ee322`.

## Known limit

The review list has a ceiling. When it is reached, staff clear the list on the Sales screen; until
then an enquiry over a daily limit is refused and the sender is told. A per-visitor check in front of
the form is a possible follow-up and not part of this change.
