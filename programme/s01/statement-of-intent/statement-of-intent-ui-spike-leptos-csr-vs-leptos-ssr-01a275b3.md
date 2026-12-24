---
document_id: "01a275b3-d8ee-74ac-9041-5cd8542b8e29"
version: 1
title: "Statement Of Intent — UI spike — Leptos CSR vs Leptos SSR"
project: "S01"
unit: "artefact:S01:statement-of-intent:4eafabf940e97193"
category: "statement-of-intent"
published_at: "2026-12-14T18:01:46.694775+00:00"
---

# Statement Of Intent — UI spike — Leptos CSR vs Leptos SSR

## Intended use

The statement of intent records the intended use of the work as follows: S01 decides by measurement whether S12 builds the conveyor UI as Leptos CSR/WASM or Leptos SSR, and records the decision as `docs/decisions/0001-ui-stack.md`. CSR is the prior; SSR is chosen only if throttled TTI exceeds 2 s or the auth flow forces cookie-based SSR. The statement is recorded in `architecture.json#/contracts` as contract `01a23f91-c19f-7a69-89b2-a7c098ec2cd7` (titled "Statement of Intent — S01", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d27-724c-9bae-af96b2d926b1`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:40:54.402532+00:00`.

## Ownership

The statement records ownership as follows: S01 is the owning programme project and a fresh session is its executor; the ADR is the only durable artifact and the spike is deleted. The ADR's `## Measured` section absorbs the eight metrics × two stacks before deletion. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:40:46.490086+00:00` and updated at `2026-12-04T05:40:54.402532+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-be5a-7977-a3fd-fb0ee3acb4e1`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:40:54.402532+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S01 decides by measurement whether S12 builds the conveyor UI as Leptos CSR/WASM or Leptos SSR, and records the decision as `docs/decisions/0001-ui-stack.md`. CSR is the prior; SSR is chosen only if throttled TTI exceeds 2 s or the auth flow forces cookie-based SSR.",
        "Measures of effectiveness": "`docs/plans/slices/S01-ui-spike.md` \u00a77: the ADR must carry 16 measured rows (8 metrics \u00d7 2 stacks), `## Decision` and `## Measured`/`## Consequences`; an SSR decision must quote TTI > 2000 ms under 4\u00d7 CPU / Slow 4G or the auth forcing condition. Supporting thresholds are 500-card first render p50, \u226595% of drag frames \u226416.7 ms with no task >50 ms, SSE\u2192DOM p95 \u2264100 ms, memory under 300 MB and no >3\u00d7 card nodes, cold build recorded (>10 min is a loop warning), five runs per stack; the spike is gone, `apps/web` is still empty, and ports 8791/8801/8802 are free.",
        "Ownership": "S01 is the owning programme project and a fresh session is its executor; the ADR is the only durable artifact and the spike is deleted. The ADR's `## Measured` section absorbs the eight metrics \u00d7 two stacks before deletion."
      },
      "created_at": "2026-12-04T05:40:46.490086+00:00",
      "enacting_actions": [],
      "id": "01a23f91-c19f-7a69-89b2-a7c098ec2cd7",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-724c-9bae-af96b2d926b1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S01",
      "updated_at": "2026-12-04T05:40:54.402532+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/plans/slices/S01-ui-spike.md` §7: the ADR must carry 16 measured rows (8 metrics × 2 stacks), `## Decision` and `## Measured`/`## Consequences`; an SSR decision must quote TTI > 2000 ms under 4× CPU / Slow 4G or the auth forcing condition. Supporting thresholds are 500-card first render p50, ≥95% of drag frames ≤16.7 ms with no task >50 ms, SSE→DOM p95 ≤100 ms, memory under 300 MB and no >3× card nodes, cold build recorded (>10 min is a loop warning), five runs per stack; the spike is gone, `apps/web` is still empty, and ports 8791/8801/8802 are free. The statement is the Phase `a` contract `01a23f91-c19f-7a69-89b2-a7c098ec2cd7` for project `01a1d039-0d27-724c-9bae-af96b2d926b1`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:40:54.402532+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
