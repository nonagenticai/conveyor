---
document_id: "01a2758e-f85c-752f-865d-3a07fc8e1385"
version: 1
title: "Inception Analysis — S06b Agent Direct Interface (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:36:26.516291+00:00"
---

# Inception Analysis — S06b Agent Direct Interface (retrospective, 2026-11-29)
## Current state

The architecture work assigns S06b the agent's direct interface to the conveyor: define the tool key every MCP tool carries, resolve a machine principal from a licence bearer, propagate that principal into attribution, and add the approval-request action an agent needs to escalate. This statement governs the retrospective record of work completed on 2026-11-09 and re-read at the 2026-11-27 snapshot.

The record's own issue register: S06b-I1 — The record claimed built but carried no charter, baseline, contract or Phase-G review; S06b-I2 — The agent app's own importer is not executed in this repository.

## Reuse sources

The member is reworked from its authored pack: the SoAW, seven Phase A–D artefacts, charter, delivery contract, registers and Phase-G review already on this lane. Its product claims rest on the suites the review names (This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved…).

## Build vs reuse

Build nothing new: the retrospective records the capability the member already delivered and the governance rows it lacked (The one-membership rule rejects zero or several memberships, so the tenant is taken from the licence. A JWT-shaped token that fails JWT verification never falls through to licence introspection. The licence service is on the request path, so its verdict is cached for at most 60 seconds, and an unrea…). Reuse the slice plan, the acceptance manifest and the existing product tests; the rework writes the record, not a second implementation.

## Risks

- S06b-R1 — The deployed agent-app task is S14's gate, so the consumer path is proven locally only
- S06b-R2 — Licence introspection is on the request path, so a licences outage refuses every machine call
