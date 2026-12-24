---
document_id: "01a27597-b683-725f-bd3e-1c456323f5b1"
version: 1
title: "Data Entity/Data Component Catalog — S12 UI Build-out (Phase C)"
project: "S12"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:52.263882+00:00"
---

# Architecture artefact

## Metadata

Type: catalog. Title: Data Entity/Data Component Catalog — S12 UI Build-out (Phase C). Version 1. Owner: the conveyor programme session. Reviewer: the Architecture Board's published standing delegation. Review date 2026-11-28. Phase A of the delivery ADM, plateau delivery. The related project is S12, the UI build-out; the record row is closed and this artefact set is the retrospective document the close gate reads. The read models the screens render.

## Entries

Each row names a read model and the action family that serves it. The UI owns none of these rows: it renders what the declaring slice serves, subscribes to the listed SSE channel where one exists, and writes only through the action invocation path. The catalog is the reason no screen needs a database client.

## Links

The models realize the capability groups: the boards group renders BoardView and CardView, authoring renders the asset and revision projections, operations renders the admin and inference views, and measurement renders the eval and benchmark rows. The technology catalog fixes the client, the transport and the test harness each model is read through.

## Document

The closure review cites this catalog when it records the screens' read contracts. The catalog also shows the app owns none of these rows, which is the evidence for the requirement that no screen calls the database.
