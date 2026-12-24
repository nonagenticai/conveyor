---
document_id: "01a27597-c0a8-773d-80e7-9afa314055ee"
version: 1
title: "Technology Standards Catalog — S12 UI Build-out (Phase D)"
project: "S12"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:54.055552+00:00"
---

# Architecture artefact

## Metadata

Type: catalog. Title: Technology Standards Catalog — S12 UI Build-out (Phase D). Version 1. Owner: the conveyor programme session. Reviewer: the Architecture Board's published standing delegation. Review date 2026-11-28. Phase A of the delivery ADM, plateau delivery. The related project is S12, the UI build-out; the record row is closed and this artefact set is the retrospective document the close gate reads. The technology standards the UI is built on.

## Entries

Every row is an existing standard: Leptos compiled to wasm, the action invocation transport, the SSE channels, the real-binary Playwright harness, the two auth modes and the signed parity contract. The UI adds no service, no client database and no second state store; the gaps #965 closed at `9ef678e0f` were test assertions inside these standards, not new components.

## Links

The standards constrain the read models and are reused by the solution concept: the action client is the only write path, the SSE client the only live-read path, and the Playwright harness the only acceptance path. A screen that departs from any of the three is a design finding, not a local choice.

## Document

This is the Phase D statement that the UI fits the estate's technology direction without an exception. The gaps #965 closed were assertions inside the existing harness, so the standard itself does not change.
