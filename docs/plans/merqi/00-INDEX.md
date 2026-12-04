# merqi — programme pack index

Status: draft (M0 registration, issue #1513) · Measured against `main@251640e2`, 2026-12-04.

This pack registers and defines the **merqi consolidation increment** of the `conveyor-buildout`
programme: the marketing and sales capability, including the w2v production toolset it depends on,
delivered inside conveyor; the growth application refactored in place; the open-source Twenty CRM
reused only if its project's inception decides so.

It exists so the next sessions can analyse the existing applications and define the target
architecture under the same standards as the buildout — MSP, TOGAF ADM, SAFe, BDD, ArchiMate 3.2,
UML 2.5.1, BPMN 2.0 — before any work package or delivery issue is created.

## Reading order

1. `M0-programme-registration.md` — the plan of record and the gate.
2. `M0/mandate.md` and `M0/programme-brief.md` — why, what, boundaries, options.
3. `M0/projects-dossier.md` — the project list and the registration staging.
4. `M0/governance.md` — roles, decision ladder, the session doctrine and the evidence rule.
5. `M0/reuse-and-dependency-map.md` and `M0/as-is-evidence-register.md` — what exists and how it is
   known.
6. `M0/analysis-plan.md` — how the next sessions audit the existing applications.
7. `M0/briefs/M1…M7` — one brief per candidate project.

## Files

| File | Category | Purpose |
|---|---|---|
| `M0-programme-registration.md` | programme-definition | Plan of record; objective, baseline, definition set, tranche plan, acceptance |
| `M0/mandate.md` | mandate | MSP mandate: drivers, objectives, boundaries, success |
| `M0/programme-brief.md` | programme-brief | Vision, benefit candidates, cost/unknowns, options, timing |
| `M0/blueprint-delta.md` | blueprint | The to-be capability in conveyor and the two client surfaces |
| `M0/projects-dossier.md` | projects-dossier | Project list, outputs, dependencies, registration staging |
| `M0/governance.md` | governance | Roles, decision ladder, separation of duties, session doctrine |
| `M0/reuse-and-dependency-map.md` | reuse-map | Reuse sources and external dependencies, each with its analysis question |
| `M0/stakeholders.md` | stakeholder-profiles | Concerns, influence, support level |
| `M0/as-is-evidence-register.md` | architecture-analysis | Measured facts, sources, unverified items, distrust register |
| `M0/analysis-plan.md` | inception-analysis | The M1 audit method, taxonomy and acceptance |
| `M0/briefs/M1-as-is-analysis.md` … `M7-cutover-decommission.md` | project-brief | One P0 §4 brief per candidate project |

## Programme increment

One programme of record remains `conveyor-buildout`. The increment is a new project class with
track `merqi`:

- **Registered now:** `M0` — this registration and definition pack, issue #1513, tranche 14.
- **Dossier candidates (not yet seed rows):** `M1`–`M7` — registered individually when their first
  unit is opened. The design-pack gate refuses a non-built project with no open unit
  (`docs/design/scripts/check-coverage.cjs`), so the seed must not carry a project the queue cannot
  yet see. This is the owner's staging: registration and documentation first, then the analysis and
  architecture units, then work packages and delivery issues.
- **Tranches:** 14 (`M0`, `M1`, `M2` — define), 15 (`M3`–`M6` — deliver), 16 (`M7` — retire).

## The standards, in one line each

| Standard | Skill | Gate |
|---|---|---|
| MSP | `programme-manager`, `pmo-lead`, `business-analyst`, `project-manager`, `benefits-manager` | `tranches.review`; benefit profile completeness; P0 §4/§6/§7 |
| TOGAF ADM | `programme-architect`, `solution-architect` | live `architecture_contract`; Phase-G compliance; waiver |
| SAFe | `programme-manager`, `project-manager` | PI plan and demo evidence inside the tranche |
| BDD | `bdd-delivery`, `issue-create`, `issue-pickup`, `issue-deliver` | `scripts/ci/board.py --contract/--dor` |
| ArchiMate 3.2 / UML 2.5.1 / BPMN 2.0 | the three `*-modeller` skills | `scripts/ci/check-modelling-skills.py --all` |

The full map, including the artefacts and the decision ladder, is `M0/governance.md`.

## Evidence rule

Every statement about existing behaviour is one of:

- **measured** — a repository path or symbol, a command output, a log line, or a row count, with the
  ref it was measured at; or
- **unverified** — recorded as a claim to re-measure, never relied on as fact.

Code existence is not function. Nothing is ported because it exists; a surface that serves no
benefit is dropped, and the drop is recorded and signed. Baselines are measured while the old
practice is still observable, and `unmeasured` is never written as zero.

## Open decisions (owner)

- Gemba Walk placement of the Marketing and Sales work surfaces — M2 proposes, the owner decides.
- Whether the w2v Studio stack is "fully in scope" as the production-layer toolset in conveyor (this
  pack's reading) or as something broader — M1's inventory verifies the boundary.
- Twenty fork depth — M6's inception, informed by M2.
