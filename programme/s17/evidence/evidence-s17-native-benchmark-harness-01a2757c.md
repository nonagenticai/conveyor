---
document_id: "01a2757c-8708-727d-97bb-c432302d736c"
version: 1
title: "Evidence — S17 Native benchmark harness"
project: "S17"
unit: "S17"
category: "evidence"
published_at: "2026-12-14T17:02:51.913781+00:00"
---

# Evidence — S17 Native Benchmark Harness (retrospective, 2026-11-27)

## Claim

S17 is built and its acceptance is proven by `acceptance/programme/S17.toml`: the banked parity oracle 555/555, the gold control 50/50, the empty control 0/50, the golden eval scripts 50/50, the exact McNemar vectors, RLS on the four tables, the fail-closed sandbox, the deterministic Job name, no answers to producers, no benchmark action in AGENT_TOOLS and the live compute-1 lifecycle.

## Evidence

The evidence is docs/evidence/S17-CORE.md (the 2026-11-09 build and the 2026-11-22 live run), the four benchmark tables, the seed artifact and image lock, the banked fixtures, the parity/specgen/benchmark_jobs/prune tests, the sandbox_live.rs live run with its Job `swb-7fa599e09fc0-conveyor-live-proof`, and the `v1-s17-1` resolution at `bf2bb4c6ec8a013dbc7027a992cb7a5e90aa7d74`.

## Verification

Verification is `verify-project.py --project S17` at a fresh snapshot: 15 checks plus the gate, 0 failures. The gate binaries are the plan's §7 commands; the live sandbox test is deployment-gated and its result is recorded rather than run in CI. The findings ledger verifies with `scripts/verify-findings.py` (200 findings, 183 resolved).

## Links

The links are the slice plan, the acceptance manifest, the seven A–D artefacts and the architecture-artefact index, the delivery contract, the Phase-G review and the S17-CORE receipt. The plan is `docs/plans/slices/S17-benchmark-harness.md`; the manifest is `acceptance/programme/S17.toml`; the receipt is `docs/evidence/S17-CORE.md`.

## Gap

The gap is the conveyor arm: S17 ships its columns and refuses it 409 arm_not_ready until S18 lands with its S13/S15 dependencies. The second gap is the live proof's estate dependency: a re-run needs the compute-1 grading node and the digest-pinned image, and a missing config is the fail-closed 503. Neither gap is a non-conformance; both are named risks S17-R1 and S17-R2.
