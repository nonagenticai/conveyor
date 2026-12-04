---
document: merqi/M0-governance
version: 1
status: draft
project: M0
category: governance
owner: pmo-lead
reviewer: SRO
review_date: 2027-01-15
---

# Governance — merqi consolidation increment

## 1. Roles

| Role | Holds | Decides |
|---|---|---|
| Owner / SRO | the mandate, the tranche reviews, the business case | continue/pause/stop; acceptance of the definition set; consolidation posture; operating model; implementation decision |
| BCM | benefit ownership | benefit profiles and realisation (after M1 baselines) |
| Programme manager | tranche plan, registers, baselines | prepares the review evidence; never signs it |
| Programme architect | architecture contracts, ADM phases, waivers | Phase-G compliance; the contract is approved by the Board |
| PMO lead | registers, change control, assurance calendar | the unit protocol's mechanics |
| Business analyst | project brief and inception | the brief's completeness; never its approval |
| Solution architect | delivery-level design | the design handed to build; the Board approves |
| Quality manager | standards fixpoint, closure evidence | independent acceptance |
| Release manager | release receipt, cutover, live probe | proves deployed state; never signs go-live |
| Operations | incident, runbook, mitigation | the operational response |

**Separation of duties.** The role that builds a gate's subject never certifies it. No session
writes `owner`, `approved_by`, `SRO` or an approval row on the owner's behalf; it prepares the
evidence and the recommendation, and the human signs. A question is an approval, and its decision
records who decided.

## 2. Decision ladder

1. **Owner/SRO** — mandate, tranche reviews, benefit acceptance, the input-only posture, the
   Marketing/Sales operating model, and the implementation decision after the design validation.
2. **Programme Board** — architecture contracts, waivers, significant scope changes.
3. **Programme manager / PMO** — baseline changes within an authorised tranche, register upkeep.
4. **Project roles** — delivery decisions inside the contract; deviations are decision records.

## 3. Session doctrine — the exact standards

| Work | Standard | Skill to load | Artefact | Gate | Fresh verifier |
|---|---|---|---|---|---|
| Programme registration, tranche review, baselines | MSP | `programme-manager`, `pmo-lead`, `project-manager` | programme brief, dossier, tranche plan, tranche review, baselines | `tranches.review`; P0 §4/§6/§7 | `quality-manager`; `aa-pr-auditor` on the PR |
| Benefits | MSP | `benefits-manager` | benefit profile (six groups) + benefits map | baseline, target, method, owner | `quality-manager` |
| As-is analysis, project brief | MSP + BDD | `business-analyst` | project brief, inception analysis, disposition register | evidence per claim; `Verify:` per scenario | `validator-deep` → `aa-pr-auditor` |
| Architecture (ADM, artefacts, compliance) | TOGAF ADM | `programme-architect`, `solution-architect` | `architecture_contract`, PSA/HLD/SD sets, typed artefacts | Phase-G compliance; live contract; waiver | `programme-architect` (fresh) for Phase-G; `aa-pr-auditor` |
| ArchiMate / UML / BPMN models | ArchiMate 3.2 / UML 2.5.1 / BPMN 2.0 | `archimate-modeller`, `uml-modeller`, `bpmn-modeller` | typed `architecture_artifact` rows + rendered document | `python3 -I scripts/ci/check-modelling-skills.py --plan <plan> --require-model`; BPMN human review | `quality-manager` |
| Delivery cadence (PI plan, demo evidence) | SAFe | `programme-manager`, `project-manager` | PI plan and demo evidence inside the tranche | the tranche review reads it | `quality-manager` |
| Delivery units | BDD | `bdd-delivery`, `issue-create`, `issue-pickup`, `issue-deliver`, `delivery-unit` | unit issue (story, `@verify` per scenario, INVEST DoR, per-scenario DoD), one PR | `scripts/ci/board.py --contract/--dor`; required PR check | `validator-deep` → `aa-pr-auditor`; `quality-manager` for live |
| Unit record reconciliation | — | `programme-sync` | the `development_project` row matches GitHub | never invent the live digest | `quality-manager` |
| Release and cutover | — | `release-manager`, `operations` | release receipt, live probe, postmortem | deployed identity; #302/#303 | `quality-manager` |

Role skills live in `.claude/skills/`; the fresh-verifier agents (`validator-fast`,
`validator-deep`, `aa-pr-auditor`) are user-level agents in `~/.claude/agents/`, so a spartan
environment may not expose them — `quality-manager`'s independent acceptance is the repo fallback.
The operational start sequence, the first-unit recipe and the per-project cards are
`M0/session-playbook.md`.

## 4. Lane and PR rules

- One issue = one branch `issue/<n>-<slug>` = exactly one PR (`Closes #<n>`); slices are commits.
- Work in `.worktrees/issue-<n>`; never commit in the shared root.
- The PR opens only when the issue's acceptance is green locally; no draft PR, no push to probe CI.
- CI budget: the PR's full run and its merge, plus at most one fix run after a red.
- A defect found mid-flight is another commit on the lane; it does not open a second unit.

## 5. Evidence discipline

- No claim about as-is behaviour without a source: `path:symbol`, a command output, a log line, or a
  measured row count; otherwise mark `unverified`.
- Code existence is not function. A feature is counted only when exercised or evidenced.
- Nothing is ported because it exists; a surface that serves no benefit is dropped and signed.
- Baselines are measured while the old practice is observable; `unmeasured` is never zero.
- No invented metrics, no placeholder success, no "completed" without the acceptance output.

## 6. Change control

A baseline change (scope, tranche, benefit, architecture contract) goes through `programme-manager`
change control; a deviation from the contract is a decision record, not a silent fork. The
tranche-14 review reads the M0 evidence; it does not rewrite the baseline.
