# Blog programme — index

The blog programme turns `BLOG-SPEC.md` v1 (homepage `docs/BLOG-SPEC.md`, 2026-12-06) into a
conveyor process: one project per article, one workflow run per article, builtin Rust tools for
research, evidence, checking and publication, and a published architecture register.

- Rollup: #1709
- Inception unit: #1711
- Baseline: `main@d8bb574bb927b90678a7858af2de4b84db610d0c`, measured 2026-12-06
- Live tenant: `nonagentic`; public tenant slug resolved at publication time
- Programme: `conveyor buildout` (`01a1d039-0d24-7d16-ae52-4841e96ccfac`); tranche `pending`
- Project: `BLOG-PROGRAMME` (`01a24d28-ff17-713e-9270-5e00b83ee86a`), project type `architecture`,
  created 2026-12-06; the architecture register attaches to it
- Register: `docs/architecture/blog-programme/` — 6 models, 9 diagram bindings, 4 BPMN processes

## Section coverage

Every BLOG-SPEC section has exactly one owning plan. A section named twice is owned by the first
plan and cited by the second.

| BLOG-SPEC § | Plan |
|---|---|
| §1 What the blog is for | B01 |
| §2 The five series | B05 |
| §3 The argument shape | B05 |
| §4 Citation discipline | B03 |
| §5 Evidence discipline | B03 |
| §6 Front-matter contract | B09 |
| §7 Labels, chips and the reading experience | B09 |
| §8 Retrieval discipline | B07 |
| §9 Role relevance | B09 |
| §10 Sharing | B09 |
| §11 Styling and accessibility | B09 |
| §12 Naming and URLs | B09 |
| §13 The review checklist | B06 |
| §14 Anti-patterns | B06 |
| §15 Workflow | B01 |
| §16 Governance of this spec | B10 |

Research questions, the backlog and the taxonomy stay in the homepage repo; B01 reads them at a
pinned ref and B07 writes them only through the publish PR.

## Plans

| Plan | File | Area | Depends on |
|---|---|---|---|
| B01 | `B01-programme-and-delivery-model.md` | Programme and delivery model | — |
| B02 | `B02-commissioning-and-claim.md` | Commissioning and claim | B01 |
| B03 | `B03-research-and-evidence.md` | Research and evidence acquisition | B01, B04 |
| B04 | `B04-dossier-data-model.md` | Dossier and evidence data model | B01 |
| B05 | `B05-divergent-authoring.md` | Divergent authoring | B04, B09 |
| B06 | `B06-review-and-validation.md` | Review and fact validation | B04, B09 |
| B07 | `B07-publish-and-retrieval.md` | Publish and retrieval verification | B01, B08 |
| B08 | `B08-engine-enablers.md` | Engine and platform enablers | — |
| B09 | `B09-content-contract.md` | Content contract, taxonomy and site furniture | — |
| B10 | `B10-programme-governance.md` | Programme governance, metrics and spec change | B01, B04, B06, B07 |

## Phase 2 — the production seam

The five phase-2 plans close the blog production seam that phase 1 left open: prose becomes the
homepage article HTML, figures splice from a committed source-and-render pair, research ingestion is
typed, the two phase-1 defects are closed, and a deterministic recorded run proves the seam end to
end.

- Rollup: #1940
- Unit: #1941
- Baseline: `main@6a5199d1b4fea99af0d1515156b5977184a55908`, measured 2026-12-09

| Plan | File | Area | Depends on |
|---|---|---|---|
| R01 | `R01-render.md` | Render prose into the homepage article shape | B05, B09 |
| R02 | `R02-figures.md` | Figures and the committed source/render pair | R01, B07, B09 |
| R03 | `R03-ingestion.md` | Typed research ingestion on the dossier seam | B03, B04 |
| R04 | `R04-defects.md` | Phase-1 defects: slice ids and the OG fourth line | B05, B07 |
| R05 | `R05-integration.md` | End-to-end deterministic run and artefacts | R01, R02, R03, B07 |

## Phase 3 — fan-out, convergence and typed evidence

The six phase-3 plans lift the v1 ceilings B05 and B02 named (B08's `foreach` landed 2026-12-07),
give research and review one isolated step per claim and per sentence, and move the evidence ledger
from a document-only store to the five typed tables B04 designed.

- Unit: #1979
- Baseline: `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47`, measured 2026-12-09
- Depends on: PR #1959 (phase-2 lane) merging before the lane is based on main

| Plan | File | Area | Depends on |
|---|---|---|---|
| R06 | `R06-framings-fanout.md` | N-framing divergence by `foreach`, collected cores, bounded judge prompt | B05, B08 |
| R07 | `R07-research-fanout.md` | Per-claim research plan and `blog.research` workflow | B03, B04, B08 |
| R08 | `R08-review-convergence.md` | One verifier per unresolved sentence and deterministic convergence | B06, B08 |
| R09 | `R09-typed-evidence.md` | Five typed tables, rows authoritative, evidence at the gate | B04, B06, B07 |
| R10 | `R10-defects.md` | OG reintroduction guard and publish plan validation | R01, B07 |
| R11 | `R11-integration.md` | Variable-N deterministic run, model and studio | R06, R07, R08, R09 |

## Plan template (every B## file)

1. `## Context` — the spec sections owned, and what the area is for. One paragraph.
2. `## Current state` — what exists today, with `path:symbol` evidence. Name the Python script or
   agent behaviour being replaced where one exists.
3. `## Target design` — how the area runs in conveyor: projects/cards, processes, procedures,
   agents, workflows, tools, documents, gates. Concrete names.
4. `## Critical assessment` — what conveyor does not yet have, what must be built, what is
   rejected and why. This section is the value of the plan; a plan without it is a wish list.
5. `## Tools and engine changes` — the builtin actions and platform changes this area owns, with
   inputs/outputs. Reference `B08` for shared platform changes rather than restating them.
6. `## Acceptance criteria` — one Gherkin `Feature:`, 4–8 `Scenario:`s, each with `@verify=B0N.M`,
   `Given`/`When`/`Then`, followed by a `Verify:` line immediately after the block.
7. `## Dependencies` — typed edges to the other B## plans and to the unit issue.
8. `## Out of scope` — what this area explicitly does not do.
9. `## Open questions` — anything the design cannot settle.

## Evidence rules

- Every conveyor capability claim names a path at a commit, a PR, a migration or a dated metric.
  A capability that does not exist is written as absent.
- No private repository slug, hostname or credential in these plans.
- Scenario ids are `B01.1` … `B10.9`, unique across the programme.
