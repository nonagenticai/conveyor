---
document_id: "01a2758e-00d7-7219-8074-5eeb486a6b06"
version: 1
title: "Inception analysis — S00 usage inventory (retrospective, 2026-11-26)"
project: "S00"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:40:34.769054+00:00"
---

# Inception analysis — S00 usage inventory (retrospective, 2026-11-26)

## Current state

S00 is the measurement slice of the rebuild. At inception the programme held four source systems
and no inventory of what they serve or what is actually called: fr served 785 operations across 616
paths, RM declared 314 route decorators, Planka exposed 67 OpenAPI paths and n8n held 348 workflows
(332 active). Usage evidence was uneven — n8n's `workflow_entity.nodes` is durable, Loki holds 24 h,
`execution_entity` holds three days and 470 rows, Planka's database carries five test cards and fr's
`approvals` table is empty while `conveyor_flow_runs` holds 693 rows. Porting the full surface would
have rebuilt operations nothing calls; porting only the served specs would have dropped handlers that
are called but absent from them.

## Reuse sources

The inventory reuses, rather than recreates, every surface list: the fr `served-spec.lock.json` plus
its live OpenAPI, RM's `src/routers` decorators and mount map, Planka's `docs/openapi.json`, and the
n8n workflow nodes. Its evidence reuses the durable and sampled sources the plan ranks A > B > C > D >
E and stores the class per row, so a later reader can see why each surface is `used` or `dropped`.

## Build vs reuse

There was nothing to build: S00 adds no table, action, event or module. The decision was to **reuse
the measurement path and publish one signed contract** — `parity/parity.yaml` with `parity/schema.json`,
four per-app surface manifests, and the evidence files. Every later slice consumes the `parity_ids`
from that list instead of keeping a private feature list, and S14 gates on 100 % of `used`.

## Risks

- The measurement window is short: the two Loki samples are 24 h apart and `execution_entity` holds
  three days, so a quarterly-only caller can read as unused. The plan mitigates this by requiring
  class A (durable call sites and active n8n nodes) to make `used` on its own, and by re-sampling
  every B-only `used` row before sign-off.
- The dated samples cannot be re-measured: the live sources have moved on. The record states the
  limit rather than hiding it (risk row, 2026-11-26).
- A `used` id that no later slice builds breaks S14's 100 % gate. The sign-off binds every `used`
  id to an acceptance string and every `dropped` id to a named decision or replacement.
