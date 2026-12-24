---
document_id: "01a2759a-30c4-7743-ae25-512b72960ebb"
version: 1
title: "Architecture Analysis — T1"
project: "T1"
unit: "T1"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:26.897939+00:00"
---

# Architecture Analysis — T1

## Current state

Section 12 defines T1 as the plan spine: `wbs_node`, `project_baseline`, `project_register_item`, `project_dependency`, programme `shared_config` and cadence, `programme_tranche`, `benefit_profile`, `benefit_link` and the programme-definition kinds, project types and the Definition of Done. The slice turns the work hierarchy into rows and gates, so a project's plan is a baseline against a computed forecast and its changes are controlled. The gate is executable: one project with a baseline, a change request and a refused self-approval; WSJF recomputed from inputs; the portfolio view listing the in-flight set; a dependency cycle refused; a benefit profile without baseline, target, method or owner refused; and a benefit-map edge naming its five levels.

## Options considered

WSJF is arithmetic over four typed integer inputs and is recomputed, never stored, which chooses derivation over a saved score. The register is one `project_register_item` carrying the kind (risk, issue, assumption, dependency, benefit, change) rather than per-kind tables, and a change request carries a scope/schedule/cost/risk impact block and records the person's rationale while existing runs keep their pins. A project dependency is an edge (`blocks | needs | supersedes | informs`) with a cycle refused at creation, and a programme's shared configuration is inherited by its projects rather than copied into each. A benefit profile is refused without baseline, target, method and owner, and a benefit-map edge must name all five levels, which chooses measurable benefits over capability claims.

## Risks

Self-approval is the first risk: a change request or baseline change decided by its own proposer must be refused, which the gate exercises. An unmeasurable benefit is refused at creation rather than discovered at realization, and a transition that never measured its baseline cannot report a benefit realized (D62). A dependency cycle would make the plan graph unorderable, so it is refused at creation rather than detected at schedule time. A baseline is a frozen approved snapshot while a forecast is computed, so a plan edit cannot silently move an approved baseline; only a change request drafts a new one.

## Dependency map

T1 sits after T0 in the chain and before T2 and T3; T9/T10 come after T1/T3, T19 after T1–T3 and T20 after T0, T1 and T2. T13 (tool spine) is ordered after T2, so T1 is not blocked by the tool estate. The direction is the plan spine → programme/architecture/delivery roles: PM, the SAFe cadence, MSP tranches and the ADM all bind to `wbs_node`, `project_baseline`, `project_dependency` and `project_register_item`, and none of them may invent a second register or baseline. `programme_tranche` and `benefit_profile` feed the tranche review and realization path, but the measurement rows stay owned by T1's tables.

Sources: docs/SPEC_V2.md (§12, §14, §15.1)
