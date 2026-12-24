---
document_id: "01a2757d-3b6e-7393-bd65-f6a909420bfd"
version: 1
title: "Inception Analysis — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: "T8"
category: "inception-analysis"
published_at: "2026-12-14T17:03:33.156570+00:00"
---

# Inception Analysis — T8 Organisational memory (retrospective, 2026-11-28)

## Current state

Before T8 a programme's learning lived in conversation, retrose prose and the memory of whoever was in the session. Nothing refused a one-observation conclusion, and nothing recorded who had agreed to it, so a bad run could become policy by repetition.

## Reuse sources

The project reuses the conveyor's own rows and primitives: documents, the approval store and the run ledger. It adds one migration (0069) and two test files. It does not add a second memory store, an embedding index or a machine-learning pipeline.

## Build vs reuse

Build: the lesson lifecycle, the independence rule and the promotion gate. Reuse: the approval primitive and the run ledger. Do not build: incident references (T7), the promotion-rate metric (#84), retro authoring (#82), or a second memory copy in the agent platform.

## Risks

The main risk is a rule enforced only in the action layer, so the independence check is also a database constraint and the store test proves it. The second is a memory that records conclusions without provenance; every promoted lesson therefore carries its references and its reviewer.
