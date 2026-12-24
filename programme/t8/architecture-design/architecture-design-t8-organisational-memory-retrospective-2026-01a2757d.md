---
document_id: "01a2757d-3e24-7690-9458-35dc71d28939"
version: 1
title: "Architecture Design — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: "T8"
category: "architecture-design"
published_at: "2026-12-14T17:03:37.373866+00:00"
---

# Architecture Design — T8 Organisational memory (retrospective, 2026-11-28)

## Context and boundary

T8 is the conveyor's organisational memory. Inside: the lesson row and its lifecycle, the evidence references and their independence rule, the promotion approval, and the refusal behaviour. Outside: incident references (T7), the promotion-rate metric (#84), retro authoring (#82), and any second memory copy in the agent platform.

## Aggregates, tables and actions

One aggregate, `lesson`, with proposed, reviewed, promoted and rejected states; migration 0069 adds the lesson and evidence tables and the constraint that refuses one independent reference; the promotion is an approval row through the existing primitive, not a new gate mechanism.

## Decisions

Four decisions: a lesson is proposed, never written as doctrine; two independent references are required; a person's review promotes or rejects it; a bad run's lesson is recorded as proposed and never promoted. Each is a test, and the independence rule is also a database constraint.

## Acceptance

The acceptance is the three action scenarios in `lessons.rs`, the store constraint test in `store/tests/lesson.rs`, and the delivery's merge and preflight identifiers. The closure review records the decision and the T7 limitation.

## Architecture artefacts

The seven A–D artefacts record the seats, the drivers, the requirements, the lifecycle concept, the capability, the rows and the standards. The published index is their entry point, and the design's links are the artefact chain.
