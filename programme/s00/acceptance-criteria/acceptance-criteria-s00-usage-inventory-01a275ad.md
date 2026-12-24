---
document_id: "01a275ad-57f4-7789-9f09-d876152783dc"
version: 1
title: "Acceptance criteria — S00 usage inventory"
project: "S00"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:54:24.242873+00:00"
---

# Acceptance criteria — S00

## Scenarios

Each scenario is one check of S00's acceptance manifest:

- **S00-project** — S00 is closed.
- **S00-baseline** — the scope baseline is approved; the close gate reads the approved row.
- **S00-charter** — the charter asset exists and the charter gate is approved.
- **S00-closure-outputs** — the declared closure outputs are declared and published.
- **S00-contract** — a live board-approved delivery contract exists.
- **S00-review** — the Phase-G review cites a published standing delegation.
- **S00-closure-gate** — the closure gate was decided by an approver other than its requester.
- **S00-waivers** — no active waiver is expired or owned by its reviewer.
- **S00-pi-cadence** — the project's PI has a cadence row and a backlog-refinement row.
- **S00-wsjf** — every WBS deliverable carries the four typed WSJF inputs.
- **S00-demo-credits** — every accepted deliverable has a demo credit carrying its evidence.
- **S00-product** — no open P0 product finding remains for the project.
- **S00-artefact-standard** — every mandatory standard artefact this project owns is evidenced.
- **S00-rework** — no unresolved P0/P1 rework package remains for the project.

## Verify commands

`python3 scripts/verify-project.py --project S00 --snapshot <fresh snapshot>/data` runs the manifest;
the command checks (`S00-charter`) shell through `scripts/programme-record.py --check`.

The manifest run takes a fresh snapshot's `data` directory, and the command checks such as `S00-charter` shell through `scripts/programme-record.py --check`, so the same manifest can be re-run against a clean snapshot and read the live programme record.

## Results

The recorded receipt `docs/evidence/rework/S00.json` (2026-11-26) is **green**: 15 checks, 0 failures,
gate "The A–D artefacts, the closure review and the declared outputs exist; the project re-closes
through the one gate."

The receipt is the recorded evidence at `docs/evidence/rework/S00.json` dated 2026-11-26, and it is the basis for the accepted status below.

## Status

Accepted at the receipt's snapshot; the project is closed and its tranche-0 review recorded
`continue`.

The status is therefore accepted on the recorded evidence of 2026-11-26: the manifest is green at that snapshot with 15 checks and 0 failures, and no open item remains against S00's acceptance.
