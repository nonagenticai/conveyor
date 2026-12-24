---
document_id: "01a26643-dff4-70f7-ab5c-47dbd9ef38f4"
version: 1
title: "Evidence — S16 Inference ledger and prompt audit"
project: "S16"
unit: "S16"
category: "evidence"
published_at: "2026-12-11T18:13:52.919963+00:00"
---

# Evidence — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)

## Claim

S16 delivers an inference ledger and a prompt audit: one durable, tenant-scoped row per model call carrying the prompt's identity, the token counts and both cache classes, with a publish path that refuses a high prompt-audit finding absent a logged acknowledgement.

## Evidence

The three tables with row-level security forced; the capture seam in `crates/actions/src/invoke.rs`; the suites `inference_capture`, `inference_live`, `prompt_audits`, `registry` and the store's cache constraint test; and the receipt `docs/evidence/rework/S16.json` read at the 2026-11-28 snapshot.

## Verification

`python3 scripts/verify-project.py --project S16 --snapshot <pinned>/data` reproduces the receipt, and `cargo test -p conveyor-actions --test inference_capture` reproduces the field-for-field check. Every libtest filter in the manifest is listed before it is run, because a filter that selects zero tests exits 0.

## Links

`docs/plans/slices/S16-inference-audit.md`, `acceptance/programme/S16.toml`, the Phase A–D artefacts in this pack's index document, and the tranche-7 exit record.

## Gap

The live-router rehearsal is not proved: it needs a router token and is marked ignored, so the field-for-field property is evidenced against the router's schema and the seam rather than against a live provider response. The two prune schedules the ninety-day retention needs are S17's and are absent from the record.
