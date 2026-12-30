---
document: architecture/owner-decisions-2026-12-30-telegram
version: 1
status: current
owner: programme-owner (decided 2026-12-30)
prepared_by: delivery session issue #4451
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
related_project: T0
rationale: the owner's answer of 2026-12-30 that Telegram stays for approvals, recorded with the question and both options; it settles that approvals through Telegram stand beside SPEC_V2 D83; wider use of Telegram and the webhook connector are not decided here.
---

# Owner decision — Telegram stays for approvals (2026-12-30)

The owner's answer reached the delivery session through the coordinating session. No `owner`,
`approved_by` or `SRO` row is written by this record, and it accepts no work package.

## 1. The question and the answer

**Question asked:** "The specification contradicts itself on Telegram. Decision D83 (13 December)
allows only the website, the Gemba Walk and MCP. Other parts, including D31, say that people can also
approve things through Telegram. Which applies?"

**Options offered:**

- "No Telegram": D83 applies; Telegram is removed from the specification and the approved list, and
  its code gets a removal task.
- "Keep Telegram for approvals": Telegram stays as an extra way to approve work, and D83 gets that
  exception.

| Decision | Owner answer (2026-12-30) |
|---|---|
| `TELEGRAM-APPROVALS` | "Keep Telegram for approvals" |

## 2. What it means

- Telegram stays as a channel for approving work, beside the three user surfaces of
  `docs/SPEC_V2.md` D83.
- Any other surface still needs its own decision, as D83 says.

## 3. Not decided

- **What Telegram does beyond approvals.** The question did not mention it. By default the connector
  may run 22 actions (`crates/actions/src/channel/mod.rs`), among them `projects.create`,
  `projects.close` and `process_runs.start`; `docs/SPEC_V2.md` §10.1 calls it a work and approval
  surface, and `docs/SPEC.md` gives it notifications. This record neither approves nor withdraws that
  use.
- **The `webhook` connector.** The question did not name it. `docs/SPEC.md` D31 is the only decision
  that names it.
