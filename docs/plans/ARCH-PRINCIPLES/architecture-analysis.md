---
document: ARCH-PRINCIPLES/architecture-analysis
version: 1
status: draft
project: ARCH-PRINCIPLES
category: architecture-analysis
artifact_kind: analysis
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Architecture analysis (PSA)

## Context

ARCH-PRINCIPLES delivers capability **C-19 Architecture governance and compliance** at ADM phase
**preliminary**, plateau **psa**, for requirements **RQ-04** and **RQ-06**. Its mandatory artefacts
are `principles_catalog`, `principle_derivation` and `principle_realization`
(`architecture.contracts_list`, contract `01a2b65a-cf52-71c9-8c50-31e84489f43a`, body
`mandatory_artefacts`).

## Problem statement

The live project row's `problem_statement`: "Two conflicting principle catalogues and legacy P#
citations leave principle authority, derivation and compliance evidence ambiguous." The measured
defect (`docs/evidence/architecture-links/principles-v5-reissue.md`): `SPEC_V2 §3` carried
the retired SPEC numbering while PF-1 v4 carried its own retired numbering with different meanings, and the data architecture carried
a separate `P1–P6` / `P7–P13` series, so a `P4` citation meant either dual control or publication
and the data principles were not in the governed catalogue at all.

## Requirements

| Requirement | Statement | Scenarios |
|---|---|---|
| RQ-04 | Requirements typed condition\|constraint\|assumption\|delta; requirements, principles and ADRs are governed assets with `trace_link` | ARCHPRINCIPLES.2, ARCHPRINCIPLES.4 |
| RQ-06 | Approver != assignee/executor; D77 sole-holder exception recorded on the decision | ARCHPRINCIPLES.3, ARCHPRINCIPLES.1 |

Source: `docs/architecture/programme/models/programme_strategy.archimate.json` (elements `rq-04`,
`rq-06`); scope map in `acceptance/programme/ARCH-PRINCIPLES.toml`.

## Existing assets (measured)

| Asset | Identity | Status |
|---|---|---|
| Principles catalogue (PF-1 v5) | `architecture_artifact(type='principles_catalog')` `01a29265-dc42-7a32-9421-fda93f18518e`, artifact_version 1, row version 2, document `01a2757c-9199-7578-9358-31365340f499`, project `PLATFORM` `01a1d039-0d39-79ce-84b6-1173b94bc67f` | approved 2026-12-20; adoption 2026-12-19; supersedes v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` |
| Snapshot | `docs/architecture/principles/catalogue.v5.json`, sha256 `fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238` | 33 entries `AP-01…AP-33` |
| Projection | `docs/SPEC_V2.md` §3 | checked by `scripts/ci/check-principles.py` |
| Derivation link | `01a29266-239f-7392-a020-3f4e66ee4d76`, kind `derivation`, v5 → Architecture Requirement Catalog `01a227ab-d5d0-7615-8aa4-7cd30e0a57f6` | recorded in the reissue receipt |
| Principle realization diagram | `architecture_artifact` `01a2ab50-8e67-7ca7-8439-1eedcecf84ec`, document `01a2ab50-7b27-72cc-a981-ebaa054d61b4` | approved 2026-12-25 (`architecture.artifacts_list`) |
| Principle derivation diagram | `architecture_artifact` `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86`, document `01a2ab50-2a98-7636-a8f9-bd530949c1f2` | approved 2026-12-25 (`architecture.artifacts_list`) |
| Model manifest | `docs/architecture/arch-principles/manifest.json` (`model-artefacts/v1`, `project_key` ARCH-PRINCIPLES) | model `models/preliminary_psa.archimate.json`, artefacts `principle_derivation.json`, `principle_realization.json` |
| Acceptance proof | `scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.1…4` | 4/4 exit 0; receipt `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` |

## Stakeholders

The Architecture Board (reviews the catalogue and the Phase-G evidence), the programme office and
programme manager (project record, outputs, anchors), the programme architect (catalogue, AP-##
namespace, citation lint), delivery teams and agent sessions (one citation vocabulary), the
quality manager (evidence truth and the acceptance receipt).

## Constraints

- The snapshot is hash-bound; `docs/SPEC_V2.md` §3 is a checked projection and
  `scripts/ci/check-principles.py` refuses any divergence.
- Approved artefacts are immutable: a superseded artefact is never edited in place.
- No waiver for a live compliance review citing a retired principle id; the reviews are refactored
  into GitHub issues #3299–#3316 under #3120 (R-03, PU3.6).
- No local Rust compile: `preflight.yml` / CI is the compile and test verdict; the harnesses read
  committed files only.
- No private infrastructure reference in any published output
  (`scripts/ci/no-private-refs.sh`).

## Analysis conclusions

1. The catalogue authority problem is resolved by one approved v5 catalogue plus the crosswalk;
   the remaining risk is a legacy citation surviving in a live review, handled by the citation
   lint and the R-03 refactor.
2. The derivation/realization evidence is per entry and must exist at HEAD, which makes a
   principle's realization falsifiable (PU3.1/PU3.2).
3. Dual control is enforced at the artefact gate by a distinct-approver check (RQ-06), proved by
   the `architecture_artifact_approval.rs` test.
4. Trace links are the governed link between a model element and the operational record (RQ-04),
   proved by `arch_trace_ends.sh` CU2.1 and `crates/actions/tests/trace_link_ends.rs`.

## Links

- Project: `01a29282-42d1-725f-b781-b520b50b6b6b`
- Contract request: `01a2b65a-cf52-71c9-8c50-31e84489f43a`
- Design: `docs/plans/ARCH-PRINCIPLES/architecture-design.md`
- Snapshot: `docs/architecture/principles/catalogue.v5.json`
- Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
