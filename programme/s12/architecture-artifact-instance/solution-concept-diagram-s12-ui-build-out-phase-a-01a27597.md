---
document_id: "01a27597-b5d1-77d7-b4b3-cf0d6c781025"
version: 1
title: "Solution Concept Diagram — S12 UI Build-out (Phase A)"
project: "S12"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:50.805852+00:00"
---

# Architecture artefact

## Metadata

Type: diagram. Title: Solution Concept Diagram — S12 UI Build-out (Phase A). Version 1. Owner: the conveyor programme session. Reviewer: the Architecture Board's published standing delegation. Review date 2026-11-28. Phase A of the delivery ADM, plateau delivery. The related project is S12, the UI build-out; the record row is closed and this artefact set is the retrospective document the close gate reads. The solution concept: one web app over the served action registry.

## Entries

The diagram is six parts: the shell, the single action client, the screen modules, the SSE subscriptions, the Playwright suite and the parity coverage check. It shows the two rules that keep the app from becoming a second store — every write is an action invocation and every action is resolved from the served registry — and the one rule that keeps the suite honest, the real binary.

## Links

The capability map realizes the concept as the screen groups; the data catalog names the read models each screen renders.

## Document

This is the shape the 22 screen specs drive: each spec exercises one screen module over the action client with the real binary, and the empty, error and refusal assertions added by #965 at `9ef678e0f` sit at the same seam the happy path uses.
