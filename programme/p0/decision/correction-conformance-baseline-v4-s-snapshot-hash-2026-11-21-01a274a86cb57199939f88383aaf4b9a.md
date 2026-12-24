---
document_id: "01a274a8-6cb5-7199-939f-88383aaf4b9a"
version: 1
title: "Correction — conformance baseline v4's snapshot hash (2026-11-21)"
project: "P0"
unit: "#526"
category: "decision"
published_at: "2026-12-14T13:08:30.055904+00:00"
---

# Correction — conformance baseline v4's snapshot hash (2026-11-21)

## Context

The v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash
as `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,
and the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the
empty value came from the template asking the manifest for a single field it does not carry, so the
hash was recorded as `None` instead of the digest of the manifest itself.

## Decision

The snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` — the sha256 of its
`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated
`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.
This is a correction to the evidence line, not a re-acceptance: the acceptance and its decision
stand unchanged.

## Consequences

The v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.
The correction records the manifest hash on the evidence line only; the acceptance and its decision
remain as recorded, and no baseline entry or disposition is reopened or altered.

## Evidence

- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`
- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`

The cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated
`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the
acceptance document above is the one whose evidence line it corrects.
