---
document_id: "01a27599-0397-71fa-8f72-ec66be0fa4a6"
version: 1
title: "Architecture Analysis — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:43:17.776483+00:00"
---

# Architecture Analysis — T8 Organisational memory (retrospective, 2026-11-28)

## Current state

The analysis asked what must be true for the programme to keep what its runs taught without turning every observation into doctrine. The answer had three parts: a proposal, an independence rule on its evidence, and a person's review before promotion.

## Options considered

- A shared document that anyone may edit: refused, because it cannot refuse a one-reference conclusion and keeps no provenance.
- A machine-promoted memory with a confidence score: refused, because no person is accountable and a bad run could be promoted by its own output.
- A typed lesson with two independent refs and an approval-row promotion: chosen, because it is auditable and it names the person who decided.

## Risks

A rule that exists only in the action can be bypassed by a direct write, so the constraint is in the database too. A lesson without provenance is a rumour, so the evidence references are required at proposal time and the promotion records the reviewer.

## Dependency map

T5 supplies measured lessons from the kata loop; P0 supplies the programme definition; T7 owns incident references and is a typed refusal until it lands; T12 owns the live organisation loop that exercises the memory in production.
