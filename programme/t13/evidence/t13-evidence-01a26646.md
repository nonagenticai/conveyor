---
document_id: "01a26646-50a6-7613-81a4-a321451267fa"
version: 1
title: "T13 — Evidence"
project: "T13"
unit: "#387"
category: "evidence"
published_at: "2026-12-11T18:15:06.130398+00:00"
---

# Evidence — T13 tool platform (retrospective, 2026-11-26)

## Claim

T13 implements SPEC_V2 §11's broker, ledger, gates and storage adapter, and the six §12 clauses are proved by named wire-level tests: a bound development job calls coding through the broker; one call writes one tool_call row and one tool.called event; a destructive call without the tenant's approvals is refused; schema-invalid input is refused before the backend call; a job writes and reads a tenant-prefixed object with no S3 key in the prompt; and the compiled prompt carries no credential.

## Evidence

The proving suite is crates/actions/tests/tool_platform.rs: 17 tests, re-run for the record as 17 of 17 passed at lane head 582e2dc6 on 2026-11-22 against a fresh Postgres 18 and a counting HTTP stub. The manifest is acceptance/programme/T13.toml. The governance record is the Statement of Architecture Work 01a20271-2a37-7329-b159-28031ddcb966 under approval 01a20273-4f0f-77e6-8005-9744d1e3a574, the delivery contract 01a20277-2d08-7c91-bce6-1a8326add30c under approval 01a20277-4be1-78c6-8516-728eb4d6068b, and the scope baselines 01a20277-9131-7ee2-acad-7e40ffa8f947 and 01a20279-854d-79f6-a751-a34d51be7589. The seven A–D artefact rows 01a20275-1783-769e-9744-fa9246b22916, 01a20275-6094-70ad-89a6-512086e3a162, 01a20275-a8ee-7e43-afaa-505a452e314d, 01a20275-f69f-77aa-b414-595b4337e30c, 01a20276-3c76-793c-a765-68b0210bcb5e, 01a20276-82e4-7594-b73b-60590e969803 and 01a20276-c56b-75f2-b9bd-9ddaba1dd95f carry the authored bodies.

## Verification

Run the tool_platform suite through the build guard at the recorded sha: it needs a fresh Postgres 18 and starts a counting HTTP stub, so a refusal that called upstream moves the counter and fails. The suite serialises on one lock because the destination URL is process-global. Each of the six proofs asserts on the wire rather than on an error string, and the extra tests show a missing credential refusing 409 tool_not_ready, a call-time ceiling raise refused, the binding's sealed credential used and a keyed write replayed with one destination call. This content pack is checked offline by scripts/rework-content-check.py --project T13 before the factory reads it.

## Links

The plan section is SPEC_V2 §12 (the T13 row) over §11.1–§11.10. The governance record is the Statement of Architecture Work 01a20271-2a37-7329-b159-28031ddcb966, the delivery contract 01a20277-2d08-7c91-bce6-1a8326add30c approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545 rather than the requester 01a1e607-17d9-77d3-98d3-a43a87c4633d, the Phase-G reviews on the statement and on the delivery contract at level compliant, the tranche-3 review, and the published outputs: the project brief 01a20279-c813-754b-902b-f85be7ede1cd, the evidence 01a1f2cc-d575-7766-a4c6-a50af370f369 and the closure review. The transcript is docs/evidence/rework/T13/transcript.jsonl.

## Gap

Several limits are recorded and none is closed by this pack. The receipt lists the P1 package v1-p116-1 as unresolved. There is no production tool_binding writer (v1-p111-1), so the suite writes tool rows directly; the storage round trip uses the in-memory store when no endpoint is configured (v1-p1110-1), so live MinIO is unproved; the destructive path is proved only for its refusal, not for an approved execution; the kag-era toolkit and V1's external-action migration are recorded but not exercised by a live call; and the sub-features of v1-w4a-5, v1-p111-3, v1-p118-2 and v1-w4a-6 remain open. Two traps are carried: the destination URL is process-global, so the suite serialises, and a zero-call tool is only flagged, not yet retired, until T14 exercises the probe.
