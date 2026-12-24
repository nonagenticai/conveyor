---
document_id: "01a2759c-eb5f-76fc-a451-4cc516b94359"
version: 1
title: "Governance and organisation — M0 Programme registration"
project: "M0"
unit: "M0"
category: "governance"
published_at: "2026-12-14T17:48:24.649774+00:00"
---

# Governance and organisation — M0 Programme registration

Source: `docs/plans/merqi/M0/governance.md`, the Board record in `architecture.json`, and the
conveyor session contract. The programme is `merqi`; M0 is issue #1513.

## Roles

| Role | Holds | Decides |
|---|---|---|
| Owner / SRO | mandate, tranche reviews, business case | continue/pause/stop; definition-set acceptance; consolidation posture; operating model; implementation decision |
| BCM | benefit ownership | benefit profiles and realization after M1 baselines |
| Programme manager | tranche plan, registers, baselines | prepares review evidence; never signs it |
| Programme architect | architecture contracts, ADM phases, waivers | Phase-G compliance; the Board approves the contract |
| PMO lead | registers, change control, assurance calendar | the unit protocol's mechanics |
| Business analyst | project brief and inception | the brief's completeness; never its approval |
| Solution architect | delivery-level design | the design handed to build; the Board approves |
| Quality manager | standards fixpoint, closure evidence | independent acceptance |
| Release manager | release receipt, cutover, live probe | proves deployed state; never signs go-live |
| Operations | incident, runbook, mitigation | the operational response |

The Board (`architecture.json` `board`, key `conveyor-architecture-board`) approves principles, the
ADM profile, contracts and waivers; quorum is the chair; it cannot approve a gate it requested or
waive a deviation it owns. Positions: programme architect, domain architect, delivery lead.

## Decision ladder

1. **Owner/SRO** — mandate, tranche reviews, benefit acceptance, the input-only posture (D4), the
   Marketing/Sales operating model (D5), and the implementation decision after fresh-agent
   validation (D6).
2. **Programme Board** — architecture contracts, waivers, significant scope changes.
3. **Programme manager / PMO** — baseline changes inside an authorised tranche, register upkeep.
4. **Project roles** — delivery decisions inside the contract; deviations are decision records.

The owner answered D1–D9 on 2026-12-04, D10 on 2026-12-06 and D11 on 2026-12-07 (D11 in flight on
#1749; M0 plan §3, lines 78–85). No session writes `owner`, `approved_by`, `SRO` or an approval row
on the owner's behalf (`governance.md` §1).

## Assurance

The session doctrine (`governance.md` §3) pairs each work type with a standard, a skill, an
artefact, a gate and a **fresh verifier**:

| Work | Standard | Verifier |
|---|---|---|
| Programme registration, tranche review, baselines | MSP | `quality-manager`; `aa-pr-auditor` on the PR |
| Benefits | MSP | `quality-manager` |
| As-is analysis, project brief | MSP + BDD | `validator-deep` → `aa-pr-auditor` |
| Architecture and ADM artefacts | TOGAF ADM | fresh `programme-architect` for Phase-G; `aa-pr-auditor` |
| ArchiMate/UML/BPMN | 3.2 / 2.5.1 / 2.0 | `quality-manager`; `check-modelling-skills.py` |
| Delivery units | BDD | `validator-deep` → `aa-pr-auditor`; `quality-manager` for live |
| Release and cutover | — | `quality-manager` |

Separation of duties: the role that builds a gate's subject never certifies it. Evidence discipline
(`governance.md` §5): no as-is claim without a source; code existence is not function; nothing is
ported because it exists; `unmeasured` is never zero; no "completed" without the acceptance output.

## The unit protocol

The unit is claimed by a GitHub issue, never by a branch created first (`CLAUDE.md`; `governance.md`
§4):

1. One issue = one branch `issue/<n>-<slug>` = exactly one PR (`Closes #<n>`); slices are commits.
2. Work in `.worktrees/issue-<n>`; never commit in the shared root.
3. The PR opens only when the issue acceptance is green locally; no draft, no push to probe CI.
4. CI budget: the PR's full run and its merge, plus at most one fix run after a red.
5. A defect found mid-flight is another commit on the lane, not a second unit.
6. A delivery project records its state in a `development_project` row; `delivery-unit` owns the
   row, `issue-deliver` the git mechanics, `programme-sync` repairs it from GitHub facts.

Change control (`governance.md` §6): a baseline change — scope, tranche, benefit or architecture contract — goes through `programme-manager`; a deviation is a decision record, not a silent fork.
