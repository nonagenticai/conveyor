# #2018 — the recorded probe project is closed on the live record

Measured 2026-12-10 against the live primary (the estate's Postgres primary, tenant
`nonagentic` = `01a1cf6d-23af-7e0e-8b07-89c8f06bafb4`), through the sanctioned transport
(`conveyor admin action invoke` in the deployed pod).

## The subject

| Field | Before | After |
|---|---|---|
| project | `CONVEYOR-1921-SRE-GRANT-PROBE` | same |
| id | `01a2589f-7c3f-7f58-b423-7f4a31436cdf` | same |
| status | `active` | `closed` |
| version | 1 | 2 |
| `meta.close_reason` | — | carries the receipt below |
| `programme_id` | null (standalone) | null |

## The receipt (the unit's own live proof)

| Kind | Id | Result |
|---|---|---|
| run | `01a258a6-7ebb-7e77-844d-5858d4c876ed` | succeeded 2026-12-09 03:34:06–03:35:17 +01 |
| tool call | `01a258a6-e3d8-78c7-bd72-72f1b97a9b7b` | `ops.pods`, HTTP 200 |
| tool call | `01a258a6-fb64-75f8-9f66-da25c1f3cdca` | `ops.deployments`, HTTP 200 |
| tool call | `01a258a7-08c5-7bc1-855d-3b5713442a8f` | `ops.events`, HTTP 200 |

## The gate

| Field | Value |
|---|---|
| gate | `projects.close` · kind `destructive` |
| approval | `01a25fe7-2a7a-7627-be33-523ee3f6b5d1` |
| target | `project/01a2589f-7c3f-7f58-b423-7f4a31436cdf/close` (computed from `action` + `input`) |
| evidence | not a `governed_asset`/`baseline`/`lean_proof`; opened with `evidence_waiver_reason` naming the receipt |
| decision | `approve` by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (`conveyor-approver`), `decided_by_kind = human`, `via = web` |
| requester | the pod's service actor `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (distinct from the approver) |

## The read-backs

Closed row:

```
key=CONVEYOR-1921-SRE-GRANT-PROBE status=closed version=2
meta.close_reason=#1921 P3 live proof complete; receipt: run 01a258a6-7ebb-7e77-844d-5858d4c876ed
                  with ops.pods, ops.deployments and ops.events (all 200). Closed per #2018.
```

A second close is refused before anything is written:

```
projects.close refused (409): project 01a2589f-7c3f-7f58-b423-7f4a31436cdf is closed; only an
open project can be closed
```

## Why it was owed

`scripts/generate-standards.py:2422-2427` instances an epic for a project whose `status` is
`active`; a closed project is history and is not instanced. The keys that red-ed the 2026-12-09
publish were this probe's, and the register had no repair that could survive a republish while
the row stayed active.

## Observed and left alone (not this issue's scope)

- Run `01a258a1-0810-7dee-a72c-607c87acaa68` on the probe's board is still `waiting_approval`,
  and the probe board's coach interruptions carry pending `coach.ask` / `coach.kata` gates. They
  are residue of the same run, not of the project row; a cancelled-run/expired-gate repair is a
  separate unit.
