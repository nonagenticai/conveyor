---
document_id: "01a2758b-8ad1-722b-8773-208baf619c06"
version: 1
title: "Architecture Design — S08 Governance, Modelling, Render and Export (retrospective, 2026-11-27)"
project: "S08"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:34:29.100342+00:00"
---

# Architecture design

## Context and boundary

S08 owns the governance and modelling surface: Part A's registers and round-trip over S03's spine, and Part B's models, elements, relationships, views and validation over the seven model tables. It owns the two byte routes and migrations 0008-0010. It owns no UI (S12), no model search (S07), no project CRUD (S05) and no principle-conflict verdicts (S07). The out-of-scope set is the boundary this design is held to.

## Aggregates, tables and actions

Part A: 33 actions over the four S08 tables plus S03's programme, governed_asset, catalogue_entry, revision and trace_link, and S07's outline and outline_node. Part B: 35 actions over model, model_element, model_relationship, model_view, view_object, view_connection and model_validation_run, plus the validation job and four read-only computations. The two byte routes are the only non-JSON responses; every other call is an action invocation.

## Decisions

One flattened model shape for ArchiMate and UML; one parse feeding the SVG, PNG and PDF renderers; an XMI exchange that reports what it cannot carry; retention producers for the model tables. The validation job is a row-driven job, not a timer, and the four computations are reads over the same tables, so the renderer and the validator cannot disagree about what a model contains.

## Acceptance

The slice gate of SPEC §8 S8: golden SVG/PNG/PDF/XMI fixtures and Part A's round-trip as the governance floor, carried by `acceptance/programme/S08.toml` with 17 checks and the gate binaries named in the charter. A renderer change without a fixture change is refused by the golden binaries.

## Architecture artefacts

The A-D corpus this pack authors: the requirements matrix, the catalogues and the diagrams, linked to the project and the review. They are the retrospective record of the design, authored at the 2026-11-27 snapshot, and the pack's artefact index names each one.
