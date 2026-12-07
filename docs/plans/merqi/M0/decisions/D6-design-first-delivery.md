---
document: merqi/M0-decisions/D6-design-first-delivery
version: 1
status: draft
project: M0
category: decision
owner: pmo-lead
reviewer: SRO
review_date: 2027-01-15
---

# D6 — Design-first delivery: M1 evidence, one full capability design, fresh-agent validation

## Context

The pack had M2 as a target-architecture project and M3–M7 delivering slices after it. The owner
asked for a big upfront design that includes all tool development and implementation work before any
implementation decision, and then answered the follow-up questions on sequencing and validation.

## Decision

**Sequence.** M1's as-is audit runs first: it produces the evidenced capability inventory,
dispositions and measured baselines from the four input repositories and the w2v stack. The full
capability design starts from that evidence; it does not invent as-is behaviour.

**One full capability design.** M2 is expanded from "target architecture and dependency decisions"
to a single design covering:

- the marketing flows: target discovery, enrichment, multi-channel engagement, lead scoring and
  handover;
- the sales flows and CRM cards: lead intake, demo, pricing, proposal, contract, onboarding, with the
  typed lead card, its links and its pipeline board;
- content creation and analysis: the w2v production and analysis tools (`produce.still`,
  `produce.render`, `produce.qc`, `analyse.*`, `media.*`, `decks.*`) and the orchestrator's
  procedures converted to database-resident procedures and knowledge;
- any autonomy-governance gap confirmed by `M0/autonomy-governance-coverage.md`.

The design covers every flow, destination (including the reuse of existing `apps/web` and walk
destinations), action family, aggregate/table, procedure, tool, schema and licence gate. It is
reviewed and priced. **No implementation unit is claimed before the design is approved.**

**Fresh-agent validation.** The design is validated by agents that did not author it:
`validator-deep`, then `aa-pr-auditor` on the PR; `quality-manager`'s independent acceptance is the
repo fallback. The verdict is recorded as evidence in the design pack before the owner's decision.

**Owner implementation decision.** After the validation, the owner decides go/no-go and the build
order (and any execution or hosting choice the design exposes) as one recorded decision in the
register. The decision is the gate that opens M3–M7.

**This session is documents only.** It creates and updates M0 pack documents locally; it does not
implement, commit or push.

## Consequences

- M2's brief and acceptance are rewritten: M2.3 (Gemba rooms) becomes the client-surface reuse map;
  M2.4 (dependency decisions) becomes the input-only dependency confirmation.
- M3–M7 remain delivery candidates but do not start until the design is approved and the owner's
  implementation decision is recorded.
- The session playbook gains a design-validation step; the start gate no longer asks the owner for a
  Gemba placement or a Twenty fork decision, and M1 source access becomes the kickoff blocker.
- The design pack carries the fresh-agent verdict as evidence; the builder never signs its own gate.

## Evidence

- Owner answers, 2026-12-04 (this session): "Full capability design"; "M1 first, then design";
  "validation after design with fresh agents"; "only local document creation/updates during this
  session".
- `M0/governance.md` §3 — the fresh-verifier column and the separation of duties; §5 — evidence
  discipline.
- `M0/briefs/M2-target-architecture.md` — the design brief that is expanded.

## Alternatives

- **Design plus tool spikes** — rejected in favour of the full design; spikes are not the gate.
- **Tools first** — rejected: the design must cover the tool development, not follow it.
- **Design plus implementation options** — not chosen; the owner decides implementation after one
  design and its validation.
- **Incremental design per delivery project** — rejected as the owner's direction: one design before
  any implementation.

## Links

- `D4-fresh-build-posture.md`
- `D5-marketing-sales-operating-model.md`
- `../briefs/M2-target-architecture.md`
- `../session-playbook.md`
- `../governance.md`
