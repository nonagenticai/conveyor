---
document: architecture/owner-decisions-2026-12-30-m5v-video
version: 1
status: current
owner: programme-owner (decided 2026-12-30)
prepared_by: delivery session issue #4451
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
related_project: M5V, CONTENT
rationale: the owner's answer of 2026-12-30 that M5V makes videos, recorded with the question, the chosen option and the exact words; it settles D84 against merqi D11 for M5V; M5T's video tool and the provider for new footage are not decided here.
---

# Owner decision — M5V makes videos (2026-12-30)

This record complements `docs/plans/architecture/owner-decisions-2026-12-29.md`, which is unchanged.
The owner's answer reached the delivery session through the coordinating session. No `owner`,
`approved_by` or `SRO` row is written by this record, and it accepts no work package.

## 1. The question and the answer

**Question asked:** "May the video editing studio project (M5V) really produce finished videos?" The
question named the ruling of 7 December that M5V should (merqi `D11`) and the ruling of 13 December
that postponed all video production (`docs/SPEC_V2.md` D84).

**Option offered first:** "Yes, M5V makes videos (Recommended)", described as "It replaces the 13
December ruling for M5V only; other projects still don't make video."

| Decision | Owner answer (2026-12-30) |
|---|---|
| `M5V-VIDEO` | "yes m5v makes videos, but video-gen has no local gpu service for video generation at the moment." |

## 2. What it means

The answer itself speaks of M5V only. The limit to M5V, and the rule for other projects, come from the
option the owner was shown first.

- **M5V renders.** It produces finished videos, as merqi `D11` set out. `docs/SPEC_V2.md` D84 is
  superseded for M5V only.
- **CONTENT does not render.** That was already the design in D19 of
  `docs/plans/content-production.md`: it supplies video-input packs and the hand-off to M5V, and
  exposes no render action. The answer leaves that design in place and settles its open question 1.
- **Other projects** stay under D84, except for the point in section 3.

## 3. Not decided

- **M5T's tool `media.generate_video`.** merqi `D10` (6 December) puts it in M5T's delivery, merqi `D11`
  (7 December) keeps it there, and D84 (13 December) defers all video production. The question did not
  name M5T, so this record does not say which of them applies to it.
- **The provider for new footage.** merqi `D10` and `D11` use the tenant's registered `video_gen`
  service. No provider is designated yet, and the owner notes that there is no local GPU service for
  video generation at the moment. This record designates none and changes neither decision.
