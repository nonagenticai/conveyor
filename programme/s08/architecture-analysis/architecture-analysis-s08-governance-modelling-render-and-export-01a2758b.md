---
document_id: "01a2758b-8b0b-753c-bd9b-16de0d91c7f3"
version: 1
title: "Architecture Analysis — S08 Governance, Modelling, Render and Export (retrospective, 2026-11-27)"
project: "S08"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:34:29.073966+00:00"
---

# Architecture and analysis pack

## Current state

At the 2026-11-27 snapshot S08 is a closed row, version 8, with `meta.measured_status: built` and `meta.plan_status: planned`; no issue is linked. The build delivered Part A's 33 actions over the four S08 tables plus S03's programme, governed_asset, catalogue_entry, revision and trace_link and S07's outline and outline_node, and Part B's 35 actions over the seven model tables, the validation job and the four read-only computations. The two byte routes (`GET /api/models/{id}/render`, `GET /api/models/{id}/xmi`) and migrations 0008-0010 are recorded; the only contemporaneous publication the record carries is the evidence page, and the retrospective set this pack authors is not contemporaneous intent.

## Options considered

One flattened model shape for both ArchiMate and UML was chosen over a per-notation model, because two shapes would fork validation and the renderer. One deterministic renderer parsing once into SVG, PNG and PDF was chosen over per-format renderers, so the three outputs cannot disagree about the model. The XMI exchange reports what it cannot carry rather than silently dropping it; the alternative, a lossy export that claims completeness, was refused. Retention producers were chosen over ad-hoc pruning so the model tables cannot grow without bound.

## Risks

The surface is large (68 actions over two decades of tables) and its gate is fixture-bound: the golden SVG/PNG/PDF/XMI files are the acceptance, so a renderer change without a fixture change is a silent regression. The XMI exchange's incompleteness report is the honest boundary; a consumer that ignores it will believe more than the export states. The retention producers are the only defence against unbounded model growth, and they run on the server, not in the action path.

## Dependency map

S03 supplies the programme spine (programme, governed_asset, catalogue_entry, revision, trace_link) and the claim/event primitives; S07 supplies the outlines and outline nodes the governance round-trip reads; S12 consumes the render routes; T13's toolkit and T7's ops are adjacent but outside this boundary. The manifest carries 17 checks and the gate binaries `portfolio_roundtrip`, `model_profile`, `model_render`, `s08_models`, `s08_portfolio`, `golden`, `xmi_roundtrip` and `prune`.
