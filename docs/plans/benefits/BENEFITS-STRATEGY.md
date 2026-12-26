---
document: benefits/benefits-strategy
version: 1
status: draft
category: benefits-strategy
programme: conveyor buildout
owner: BCM
reviewer: SRO
review_date: 2027-01-15
---

# Benefits management strategy

This strategy governs benefits B1–B12 in `seed/programme-definition.json`: how each is measured,
reviewed and judged, who owns each step, and the operating-practice change that turns a delivered
capability into an improvement. It follows MSP as recorded in `docs/SPEC_V2.md` §8.3 and
`docs/design/Program_Architecture_and_Benefits_Realization.md` §3, and it is the programme-level
document the `benefits-strategy` output standard (`seed/output-standard.json`) requires.

**The rule that makes a benefit a claim, not a wish.** A benefit names an instrument, a source, a
baseline, a target and an owner. A capability is not a benefit, and use is not improvement. A
baseline that was never measured is reported `unmeasured`, never zero. A project output is not a
benefit; whether the operational area uses it and whether use improves performance are separate,
measured questions. A profile missing a baseline, a target, a measurement method or an owner is
refused (`docs/SPEC_V2.md` §8.3).

## Measurement methods

Each benefit names the method and the source it is read from. Where the instrument does not exist
yet, the method names the gap explicitly and the baseline is `not measured - no instrument exists`.

| Benefit | Method | Source |
|---|---|---|
| B1 Auditable decisions | Count decision rows per run from the action ledger. | the decision/action ledger |
| B2 Less bespoke tooling | Per-toolkit call counts at the tranche review; retirement is a decision. | the tool_call ledger |
| B3 Self-development | The development project's run, CI and deploy records; the lane and PR are the evidence. | the development project record |
| B4 Public collaboration | The issue registry and merged PR authors; the published outputs on the programme issues. | GitHub issue registry and the published programme issues |
| B5 One model | The T0 gate test and the absorption inventory; a second store is a defect. | the T0 gate and inventory |
| B6 Predictable delivery | `coverage.json` and `seed/programme.json` regenerated and checked in CI; the P0 checklist counts the published set. | CI regeneration of `coverage.json` and `seed/programme.json` |
| B7 Deliberated cross-department decisions | Read-time aggregates over meeting, agenda, attendance, position, approval and dependency rows. | the meeting and approval rows |
| B8 Marketing and sales outcomes | M1 BL-01 lead response time, BL-02 campaign-to-lead conversion, BL-03 manual touches per closed deal, BL-05 incident rate; re-measured after the M3/M4 transition. | `docs/plans/merqi/M1/benefit-baselines.md`; the sales, marketing and CRM stores; conveyor runs |
| B9 Website content governed path | Count page specs authored, content changes versioned and gated, and publishes accepted by the shared harness; the site inventory names each product application and domain. | `site.inventory_list` and the W1 publish records in the live record (the authoring instrument is W1's to build; `docs/plans/web-presence.md`) |
| B10 Content production in campaigns | M1 BL-04 cost per produced asset: `run_usage.cost_usd` per deliverable over one calendar month, cross-checked from `inference_usage.report` and `billing.rollup`. | `docs/plans/merqi/M1/benefit-baselines.md`; the per-programme budget |
| B11 Configuration improvement measured before adoption | C1's standing loop: a process-performance baseline per configuration subject, a causal analysis on the deviation, a versioned change on a held-out instrument, and an adoption decision with the before/after pair. | the existing instruments (benchmark_run, eval_run, kata, metrics); `docs/plans/maturity/C1-measurement-and-improvement.md` |
| B12 One governed integration boundary | The wiring report and gate: a repo-level check plus a live drill that names each bound role and refuses an unserved model or zero authority rows; reconciled against the surfaces SPEC_V2 §0.3 declares. | `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md` §13 (A1); `docs/SPEC_V2.md` §0.3 |

For B9 the read instrument exists in the live record (`site.inventory_list` and the W1 publish
records), and B9's baseline is measured 0 page specs published through the governed path at
2026-12-16. The authoring and review instrument is W1's to build; the benefit cannot claim an
improvement until the transition and post-transition measurement exist.

## Review cycle

- **Benefit readiness review** at each benefit's transition: the BCM assesses readiness before the
  superseded practice is retired. No transition enacts before its readiness check passes.
- **End-of-tranche review** continues, pauses or stops on evidence: the baselines, the benefit
  status against the profiles, the risk and issue register, and the blueprint alignment
  (`docs/plans/P0-programme-definition.md` §7). The new scope's benefits fall under tranches 14–16.
- **The review date is the tranche's `review_at`.** The seed records `review_at: null` for tranches
  14–16 until the review is scheduled; the plan does not invent a date. The document review date
  for this strategy is 2027-01-15, the date the sibling merqi and inception records carry.
- **Status is read from rows, not narrated.** A review with no evidence is refused, and a
  re-baseline goes through change control, never through the review.

## Roles and assessment

- **The BCM owns each benefit and its transition**, prepares the evidence and the recommendation,
  and maintains the profile.
- **The SRO is accountable for the coherent capability and the benefits**, and accepts each
  realization. The BCM's realization is accepted by the SRO — the role that prepares the evidence
  does not certify it (separation of duties).
- **The Programme Board** is the SRO's decision forum; its decision records who decided.
- **The programme manager owns project delivery**; a delivery milestone is not a benefit.
- **A measured claim is verified by a fresh verifier** that did not produce it, then signed by the
  SRO. No session writes an approval row, an `owner` or an `SRO` on the owner's behalf.
- **The accountable seat** for a benefit resolves through the RACI `A` over the benefit's governing
  subject — its project, else its programme (`docs/SPEC_V2.md` §8.3; the T20 position graph).

## Realization process

For each benefit the BCM runs the same procedure after delivery:

1. **Baseline** — measure while the old practice is still observable.
2. **Monitor** — track against the profile's target and method.
3. **Plan the transition** — name the readiness check and the handover.
4. **Communicate the change.**
5. **Assess readiness.**
6. **Enact** the new practice.
7. **Measure the post-transition performance** and compare with the baseline; that comparison is
   the evidence the sponsor uses.
8. **Retire the superseded practice and system.**
9. **Keep measuring** until the realization plan names who continues after programme closure.

A benefit whose baseline was never measured cannot claim an improvement.

## Embedding

A delivered capability gives a team an option; only a change of practice realizes the benefit. The
embedding activities, by benefit class:

- **B8** — sales and marketing work the conveyor pipeline board; the old applications stay
  input-only (D4), so the conveyor flow is measured on its own and no retirement is claimed.
- **B9** — content authors publish through the reviewed, versioned page spec into the shared
  harness; ad-hoc site edits are not the path.
- **B10** — campaign producers author through the converted production procedures and stay within
  the per-programme budget.
- **B11** — configuration changes are adopted against a measurement; a change without an instrument
  is refused.
- **B12** — the agent platform integrates only as an MCP consumer through the action registry; no
  second runtime is introduced.

The operational owner named in the realization plan accepts the new practice at readiness; the BCM
owns the communication and the handover.
