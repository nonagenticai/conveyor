---
document: merqi/M0-decisions/D8-three-content-projects
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D8 — Three content projects: M5A, M5B and M5C

> Superseded in part by D10 (2026-12-06): M5T precedes M5A–M5C; their outcomes stand; D6 still gates their build. The remainder of this record stands; it is superseded in part by D10 only as to the precedence of M5T.

## Context

D2 defined one delivery project, M5, whose outcome was the three missing production actions plus
the orchestrator procedure conversion. D7 fixes a content scope with three distinct outcomes
(creation, analysis, website review/redesign), and the owner chose on 2026-12-04 to deliver them as
**three projects**, not one.

## Decision

**Decided by the owner, 2026-12-04.**

1. Project **M5** is superseded as a delivery key. Its work is delivered by three dossier
   candidates:
   - **M5A — Content creation** (text/documents, stills, audio; the converted production
     procedures; the per-programme budget on paid generation).
   - **M5B — Content analysis** (production QC, campaign performance, audience/market research;
     the analysis procedures).
   - **M5C — Website review and redesign** (review report and redesign specification/mockup as
     documents; no live site changes).
2. Each project carries its own P0 §4 brief, Gherkin acceptance with `M5x.1…n` `@verify` ids,
   benefits, inception units and unit registration. The old `M5.1…M5.4` ids are not reused.
3. D2's decisions stand unchanged: the tools are conveyor actions, and the orchestrator's
   procedures and knowledge are converted to database rows, never hardcoded. Only the one-project
   delivery split is superseded.
4. M2's full capability design covers all three projects. M3/M4 depend on **M5A** for paid
   generation. M7 is blocked by **M5A, M5B and M5C**, and its parity scope is what those projects
   actually deliver (D7).
5. M5A–M5C stand as one-design projects; at the time of D8 they remained dossier candidates
   registering only when their first unit opens under the existing design-pack gate. (Superseded
   2026-12-13 by #2450: all 70 seed rows, including M5A–M5C, are registered rows; see
   `docs/plans/merqi/00-INDEX.md`.)

## Consequences

- The dossier, playbook, programme brief, coverage map and M0 registration carry the three keys;
  the old M5 brief is removed rather than left as a stale competing scope.
- A session that opens a content unit names the specific project; no unit is "M5".
- The tranche-15 list becomes M3, M4, M5A, M5B, M5C, M6; the tranche count is unchanged.
- The design gate is unchanged: no M5A–M5C build unit starts before M2's live contract and the
  owner's implementation decision (D6).

## Evidence

- Owner answer, 2026-12-04 interview: content creation and analysis are delivered as three
  projects — creation, analysis, website review/redesign.
- D7 (the scope those projects deliver); D2 (the tool and procedure decision that stands).
- The measured action state in `M0/reuse-and-dependency-map.md` §2.

## Alternatives

- **Keep one expanded M5** — rejected by the owner's answer: the three capabilities have separate
  designs, acceptance and benefits.
- **Two projects (creation + analysis)** — rejected: the owner separated website review/redesign,
  which is a distinct blueprint family and deliverable.
- **Decide the split after M2** — rejected: the briefs must exist before M2 can design against
  them, and the owner fixed the structure now.

## Links

- `D7-content-capability-scope.md`
- `D2-w2v-scope.md`
- `../briefs/M5A-content-creation.md`, `../briefs/M5B-content-analysis.md`,
  `../briefs/M5C-website-review-redesign.md`
- `../projects-dossier.md`, `../session-playbook.md`
