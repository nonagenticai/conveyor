---
document_id: "01a2758c-33c9-746a-b5a1-2d02c7467f72"
version: 1
title: "User stories — S00 usage inventory"
project: "S00"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:39:57.278473+00:00"
---

# User stories — S00

## Personas

- The **programme office** (SRO and PMO): needs a signed parity baseline so the buildout ports only used surface.
- The **S00 delivery lead**: owns the measurement and the signed `parity/parity.yaml`.
- The **architect of the later slices** (S02–S14): consumes the parity ids as `parity_ids` and gates S14 on 100 % of `used`.

## Stories

- As the programme office, I want the used surface of fr, RM, Planka and n8n measured from durable and sampled evidence, so that zero-usage features are dropped rather than ported.
- As the S00 delivery lead, I want one signed `parity/parity.yaml`, so that every later slice consumes the same ids.
- As the architect, I want the parity ids to be the only source of `parity_ids`, so that S14's gate can require 100 % of `used`.

## Scenarios

```gherkin
Scenario: the usage inventory is measured
  Given the source systems' durable and sampled evidence
  When S00 records which operations are actually used
  Then the inventory names each used operation and its evidence

Scenario: the parity baseline is signed
  Given the measured inventory
  When the programme office signs it
  Then `parity/parity.yaml` carries every used id and no zero-usage feature is carried forward

Scenario: the later slices consume one source
  Given the signed parity file
  When a slice cites `parity_ids`
  Then it cites the signed file, not a private list
```

## Verify

`acceptance/programme/S00.toml` — 14 checks; the green receipt is `docs/evidence/rework/S00.json`
(2026-11-26). The gate: the A–D artefacts, the closure review and the declared outputs exist, and the
project re-closes through the one gate.
