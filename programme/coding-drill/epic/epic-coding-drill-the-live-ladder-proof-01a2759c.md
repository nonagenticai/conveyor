---
document_id: "01a2759c-6fff-7356-974d-81057d2f107c"
version: 1
title: "Epic — CODING-DRILL the live ladder proof"
project: "CODING-DRILL"
unit: "CODING-DRILL"
category: "epic"
published_at: "2026-12-14T17:48:00.642638+00:00"
---

# Epic — CODING-DRILL the live ladder proof

## Epic

One coding agent receives a task, provisions a repository through the coding tool, lands a change
and proves its test run green on the live estate. The outcome is observable: the drill's receipt
names the repository, the change and the green run.

## Features

| Feature | Acceptance |
|---|---|
| Provision | an agent provisions a repository through the coding tool; the receipt names its id |
| Land a change | the change lands through the tool's normal path |
| Prove the change | the change's test run is green and its run id is recorded |

## Enablers

- The coding tool deployed on the estate and its tenant.
- A job binding the card executes under.
- The receipt store the drill records its rungs in.

## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 13 |
| Risk reduction / opportunity enablement | 13 |
| Job size | 3 |
| **WSJF** | **(8 + 13 + 13) / 3 ≈ 11.33** |

Ordering: the proof unblocks the coding capability every dependent build consumes, so it runs
ahead of them despite its small size.
