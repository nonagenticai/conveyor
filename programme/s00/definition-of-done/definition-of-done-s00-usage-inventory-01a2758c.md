---
document_id: "01a2758c-3424-7476-9344-ef300c8b946f"
version: 1
title: "Definition of done — S00 usage inventory"
project: "S00"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:39:57.200552+00:00"
---

# Definition of done — S00

## Acceptance criteria

The gate recorded in the manifest: "The A–D artefacts, the closure review and the declared outputs
exist; the project re-closes through the one gate." Every one of the 14 checks runs and passes.

## Evidence at completion

`docs/evidence/rework/S00.json` — the green receipt (2026-11-26, 15 checks, 0 failures) — plus the
published A–D artefacts, the closure review and the declared outputs under S00.

## Repo gate

The repo gate is the PR's `ci-public` and `preflight.yml`; the manifest's command checks shell through
`scripts/programme-record.py --check` against the published snapshot.

## Merge and closure

Merged through the one gate; the closure gate was decided by an approver other than its requester
(check `S00-closure-gate`), and the scope baseline approved (`S00-baseline`).
