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
rationale: the owner's answer of 2026-12-30 that Telegram stays for approvals, recorded with the question and both options; it settles the contradiction between SPEC_V2 D83 on one side and SPEC_V2 §6.8, §10.1 and SPEC D31 on the other.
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

- Telegram is an approval channel beside the three user surfaces of `docs/SPEC_V2.md` D83. The
  exception covers approvals only.
- Any other surface or channel use still needs its own decision, as D83 says.

## 3. Not decided

The question did not name the `webhook` connector. `docs/SPEC.md` D31 remains its only basis.
