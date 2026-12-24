---
document_id: "01a27598-ea09-7073-8c63-a383f407fba8"
version: 1
title: "Data Entity/Data Component Catalog — T8 Organisational memory (Phase C)"
project: "T8"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:43:15.215192+00:00"
---

# Data Entity/Data Component Catalog — T8 Organisational memory (Phase C)

## Metadata

Type: data entity catalogue. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase C, HLD plateau, project T8.

## Entries

Four entities: the lesson row and its lifecycle, the evidence references that must be independent, the approval row that records the person's review, and the run finding the lesson is proposed from. Migration 0069 creates the lesson and evidence tables and their constraints.

## Links

Depends on the Technology Standards Catalog: the rows live in the one Postgres primary through PgBouncer, and the lifecycle's constraints are enforced in the database as well as the action.

## Document

The catalogue records why the one-reference refusal is both an action and a database constraint: a caller that bypasses the action must still be refused, and the store test proves it. That is the difference between a rule and a convention.
