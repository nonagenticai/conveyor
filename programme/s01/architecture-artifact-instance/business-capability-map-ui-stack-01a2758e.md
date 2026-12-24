---
document_id: "01a2758e-91c7-773e-9fbb-0624c0ead3dc"
version: 1
title: "Business capability map — UI stack"
project: "S01"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:53.486276+00:00"
---

## Metadata

Retrospective diagram artefact for S01, authored 2026-11-26 from ADR 0001, the slice plan and the rework note. Phase b, plateau hld, kind diagram. The owner is the programme architect under the #526 rework delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews and the programme approver decides the gate.

## Entries

Six capabilities. The board and the chat were each built twice, in CSR and SSR, from the shared tree; the board's first render and drag behaviour is evidenced by metrics 3 and 4, its live SSE move and the chat's streaming by metric 5. Auth passes on both stacks, so it is a capability of either stack and not a reason to choose either. First paint is recorded as an SSR capability that does not survive hydration. Honest evidence and static deployment are recorded at the maturity the record supports, with the CSR decision enabling the second and not building it in the spike.

## Links

The artefact carries two typed edges: Solution concept — UI stack and Requirements catalog — UI stack, both as derivation. Both edges name other artefacts of this pack, so the set has no orphan, and they place each capability against the components that realise it and the requirements that bound it.

## Document

Purpose: name the capabilities the spike demonstrated, their measured maturity and the evidence behind each. Scope: the board, the chat, auth, first paint, honest evidence and the static deployment the CSR decision enables. The map is retrospective and dated 2026-11-26; it records what two builds measured and does not upgrade the spike to a production UI, which is S12's.
