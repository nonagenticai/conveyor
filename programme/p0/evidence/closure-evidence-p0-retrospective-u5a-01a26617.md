---
document_id: "01a26617-dc82-7721-bd33-7bea2383c9a6"
version: 1
title: "Closure evidence — P0 (retrospective, U5a)"
project: "P0"
unit: "526"
category: "evidence"
published_at: "2026-12-11T18:11:28.159091+00:00"
---

# Closure evidence — P0 (retrospective, U5a)

## Claim

The programme-definition project P0 is re-closed through its one closure gate on the record the snapshot carries — a board-approved delivery contract, an approved scope baseline, a compliant Phase-G review and a closure gate decided by an approver distinct from its requester — retrospectively and dated 2026-11-26, with one item kept open: the artefact packages that were red at the 2026-11-25 acceptance record and that the content pack supplies the content for.

## Evidence

# Closure — P0 programme definition (retrospective, 2026-11-26)

The programme-definition project P0 is re-closed through the one gate on the record the snapshot carries: the board-approved delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the approved scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the compliant Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` decided by an approver distinct from its requester. This statement is retrospective and dated 2026-11-26. It records the closure and keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record and that this content pack supplies the content for.

## Verification

- Byte check: extract the `closure` key from `docs/evidence/rework/tranche-0/rework-content-P0.json` and compare it with the bytes under Evidence; they are identical.
- Record check: the statement names the delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, the scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, the Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa` and the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`. The pack's acceptance record `docs/evidence/rework/P0.json` checks the same closure gate and reads "latest closure gate 01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda decided by a distinct approver", and checks the same scope baseline, "approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545, taken by 01a1e607-17d9-77d3-98d3-a43a87c4633d".
- Acceptance check: `docs/evidence/rework/P0.json` (schema `project-acceptance/v1`, manifest `acceptance/programme/P0.toml`, generated 2026-12-11T06:26:23Z from snapshot `ce94b75bb`) reads verdict `green` with 19 checks, 0 failures and 0 warnings; its gate reads "The definition set is published; the charter and scope baseline are approved; the closure review and close gate are recorded."
- Re-runnable check: `python3 scripts/verify-project.py --project P0 --snapshot <fresh>` is the project's acceptance run; `docs/evidence/rework/P0.md` records it green (15 checks, 0 failures) at `d7293f96`.

## Links

- `docs/evidence/rework/tranche-0/rework-content-P0.json` (the `closure` key).
- `docs/evidence/rework/P0.json` (the acceptance record); `docs/evidence/rework/P0.md` (the rework note).
- Issue #526 (the U5a retrospective rework).
- Records named in the statement: delivery contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b`, scope baseline `01a1fbb1-b05c-76b6-a5ac-7186fb859dcc`, Phase-G review `01a1fdd7-8227-7441-8f43-385bd3e186fa`, closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda`.
- This document: `01a1fddc-0c1a-779f-85fb-b25f53c9b396`.

## Gap

- The original body was never committed. Its recorded identity is sha256 `6d8dcd4f13823b2eb1dc53b6629a734622772ef1953182969c0b2ec5d1d09d21`, 2560 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the pack and the recorded facts; it is not a recovery of those bytes.
- The closure statement keeps one item open: the artefact packages that were red at the 2026-11-25 acceptance record. This evidence records that state and makes no claim that the red was cleared. The pack supplies the content, and its acceptance record generated 2026-12-11 reads green, but the record does not state when or by which acceptance the red cleared.
- The acceptance record generated 2026-12-11 checks a live delivery contract `01a23cf4-16b0-71c3-89af-1b1986f6d4de` (board decision `01a23cf4-2945-7649-8df0-b7f9edf8d614`) and a review `01a2420d-f6ef-7a68-89b3-0c9a5a393121`, not the contract `01a1fdd4-ab0f-7802-b7a7-2541a2902e6b` and review `01a1fdd7-8227-7441-8f43-385bd3e186fa` the closure statement names. The record does not date that supersession, so this body asserts neither that the later records superseded the named ones nor that both sets were ever live together.
- The record carries no authored narrative for this document other than the closure text; the Claim and Verification sections summarize the pack and the named records.
