# Owner approvals — 2026-12-30 (conveyor#4400)

Both answers were typed by the programme owner in the #4400 delivery session. The question is
quoted as it was asked, then the answer in full. The delivering session wrote this file; it records
the answers and approves nothing itself.

## 1. The conformance baseline

Asked: "Do you accept the 475-entry baseline, including the 129 new P1 gaps, as work to fix that can
only shrink from here? (yes/no)"

Answered: "yes"

The numbers: 475 is the new total and already includes the 129 additions. The 459 entries accepted
as D16, plus 129 added, minus 113 dropped, make 475. All 129 and all 113 are P1.

Scope: the 475 entries of `docs/evidence/conformance-baseline.json` over bundle `0572b41fd0`
(59 P0, 416 P1; 472 distinct rule/subject pairs, because #4474 is listed four times). They are work
to fix, not waivers.

The session's question named the 129 P1 additions since the 459. It told the owner later the same
day, before the second approval, that main's baseline holds 31 P0 entries and this one 59, and that
the 28 extra are `wbs_accepted_without_verified_dod` on the five closed ARCH projects.

## 2. The local Rust step

Asked: "Do you approve opening #4400 with the logged override for the Rust step only, so that its CI
runs those tests? (yes/no)"

Answered: "yes approved and ensure quality is achieved and you work by the book (TOGAF/MSP/SAFe)"

Conditions stated with the question: every non-Rust gate check passes on the final commit, preflight
is green on that commit, and the reason is logged and written in the pull request. If a non-Rust
check fails, the override does not apply.

## Withdrawal (owner, 2026-12-31)

Section 1 (the conformance-baseline acceptance) was withdrawn by the owner on 2026-12-31. The
475-entry acceptance recorded above never reached main and is withdrawn as authority; the
812-entry acceptance written by the delivering session for the 2026-12-30 record is withdrawn
as well. `docs/evidence/conformance-baseline.json` is restored exactly to origin/main's version
(the 152-entry recorded state). No agent-written acceptance stands; the conformance check stays
honestly red where it fails, with no waiver or masking.
