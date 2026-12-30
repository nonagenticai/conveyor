---
document: architecture/owner-decisions-2026-12-30-m5v-video
version: 2
status: current
owner: programme-owner (decided 2026-12-30)
prepared_by: delivery session issue #4451
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
related_project: M5V, CONTENT
rationale: the owner's answer of 2026-12-30 that M5V makes videos, recorded with the question, the option offered first and a summary of the answer; it settles D84 against merqi D11 for M5V; a second answer of the same day lets website reviews, SEO audits and conversion audits keep their optional video, made by M5V; M5T's video tool is not decided here and no provider for new footage is designated.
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
| `M5V-VIDEO` | M5V makes videos. No provider for new footage is designated. |

## 2. What it means

The answer speaks of M5V only. The limit to M5V, and the rule for other projects, come from the
option the owner was shown first.

- **M5V renders.** It produces finished videos, as merqi `D11` set out. `docs/SPEC_V2.md` D84 is
  superseded for M5V only.
- **CONTENT does not render.** That was already the design in D19 of
  `docs/plans/content-production.md`: it supplies video-input packs and the hand-off to M5V, and
  exposes no render action. The answer leaves that design in place and settles its open question 1.
- **Other projects** stay under D84, except for the point in section 3. They may use videos that M5V
  makes for them (section 4).

## 3. Not decided

- **M5T's tool `media.generate_video`.** merqi `D10` (6 December) puts it in M5T's delivery, merqi `D11`
  (7 December) keeps it there, and D84 (13 December) defers all video production. The question did not
  name M5T, so this record does not say which of them applies to it.
- **The provider for new footage.** merqi `D10` and `D11` use the tenant's registered `video_gen`
  service. No provider is designated yet. This record designates none and changes neither decision.

## 4. Second answer: videos for audits and other content projects (2026-12-30)

**Question asked:** "You decided that only M5V makes videos. But website reviews, SEO audits and
conversion audits now have an optional setting that makes a video themselves. What should happen to
it?"

**Options offered:**

1. "Let M5V make them (Recommended)": "The option stays, but the audit asks M5V for the video. The
   same then applies to other content projects that need one. Most work, and it keeps one place where
   videos are made."
2. "Remove the option": "These audits deliver no video any more. Simplest, but customers lose an
   existing feature."
3. "Allow it as an exception": "Nothing changes in the product. I record that these audits may make
   their own videos."

| Decision | Owner answer (2026-12-30) |
|---|---|
| `M5V-VIDEO-REQUESTS` | "Let M5V make them (Recommended)" |

**What it means**

- The blueprints `website_review`, `seo_audit` and `cro_audit` keep their optional video. They ask M5V
  for it and do not make it themselves.
- Other content projects that need a video ask M5V too. This covers the video deliverables of M5A and
  M5B, as merqi `D11` already set out.
- D84 does not change. M5T's tool stays undecided (section 3).

**State on 2026-12-30:** this is a decision, not a delivery. The three blueprints still make the video
themselves with `media.compile_video`, and M5V has no action yet that another project can use to ask
for one. Six more blueprints in `crates/produce/blueprints/` call `media.compile_video`: `action_reel`,
`course`, `demo_video`, `generic`, `lesson` and `promo`.

**Unchanged from section 3:** M5T's tool is undecided, and no provider for new footage is designated.
