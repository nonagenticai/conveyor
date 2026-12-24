---
document_id: "01a2758b-8b8b-741b-bfce-cbaf7de9cf25"
version: 1
title: "Inception Analysis — S08 Governance, Modelling, Render and Export (retrospective, 2026-11-27)"
project: "S08"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:34:28.710272+00:00"
---

# Inception analysis

## Current state

At inception the governance and modelling surface was planned, not built: the plan carried Part A and Part B as one slice with 68 actions and the render/XMI routes. The build record later shows the slice built, and the project row closed; the contemporaneous lifecycle set (charter, contract, A-D artefacts, Phase-G review and closure) did not exist at the snapshot, which is why this retrospective authors it and records that fact rather than claiming contemporaneous intent.

## Reuse sources

S03's spine (programme, governed_asset, catalogue_entry, revision, trace_link and the claim/event primitives), S07's outline and outline_node, and the fr patterns the plan's reuse section names. Reuse is the reason S08 ships four new tables rather than a parallel register store: a second register would fork the programme's own record.

## Build vs reuse

Build the governance and modelling actions, the renderer and the XMI exchange; reuse S03's register spine, S07's outlines and the action registry for every call. The two byte routes are the only new transport, and they are reads over the model tables.

## Risks

The fixture-bound gate is the first risk: the golden files are the acceptance, so the renderer must be changed with them. The second is the size of the surface: 68 actions over ten tables, with two migrations' worth of shape, and a retrospective record cannot re-prove the contemporaneous design. The third is XMI fidelity: the exchange's incompleteness report is the only honest statement of what it drops.
