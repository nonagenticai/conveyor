---
document_id: "01a27599-f657-7453-950d-1071e9dd7ae8"
version: 1
title: "Inception Analysis — SPEC-V2"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "inception-analysis"
published_at: "2026-12-14T17:45:10.942685+00:00"
---

# Inception Analysis — SPEC-V2

## Current state

V1 built one Rust application to replace fr, RM, Planka and procedure_management; it is live at `conveyor.nonagentic.ai` (main `85487a04`, 3 pods, `/health` and `/health/ready` 200 on `:8930`, deploy record 2026-11-10). The V1 build record's last whole-tree checkpoint (2026-11-09) measured 83 tables and 243 actions, with S19–S21 lanes moving the served spec past 290 ops the same day, so those numbers are a floor. V1 answers how work is carried — projects, boards, cards, runs, approvals, procedures, capabilities, capability agents, knowledge and memory, the inference ledger, the SWE-bench harness, evals and the compiled-prompt pipeline — but not who the organisation is: there is no industry, no department, no job, no programme cadence, no PM/coach/kata role, no self-development project and no operations perspective. Three things had converged by 2026-11-11: `agent` is a user of the conveyor over MCP; the agent platform's organisational hierarchy is proven (KH D106–D115); and the conveyor already has the work and the proof. The field builds agent conversations, while real organisations run on positions, work products, gates, baselines and evidence — the gap this spec fills.

## Reuse sources

V1's substrate is kept: typed actions, one schema, one binary, compiler-enforced crate boundaries and no flow generator. V1 decisions D1–D27 stand except where V2 explicitly amends them — D19 (the agent calls the conveyor's `/mcp`), D20 (capability/knowledge/memory extended by D28/D33/D36/D37), D21/D22 (amended by D46/D61: two live executor kinds behind one internal `Executor` contract, the external runtime deferred), D23 (the inference ledger, with the decision ledger beside it) and D24–D27 (benchmark, eval, hillclimb and compiled prompts as the instruments the rigour relies on) — and D14 is amended by D57 (the conveyor writes bytes directly to MinIO). The agent platform's KH concepts — industry → department(s) → job, immutable release, knowledge layers — are reused as ideas, not implementation, because the conveyor is self-contained (D33). The v4 kanban design supplies concepts to keep (the PM authority split, one coach card per interruption, the closed remedy set, the six Gets, the unique open kata signature) and mechanisms to delete (Planka state ownership, 280 generated flows, the flow generator, the open-ended coach rung, the Python substrate). Estate seams are reused rather than replaced: `strata_rag`/`strata_ingest` for retrieval and ingestion, `inference-router` for text, `laya` for System-1, MinIO for bytes, and `billing_service`/`licenses` for charging and entitlement.

## Build vs reuse

V2 adds the organisation and the work hierarchy as executable rows and gates: the organisation spine (`industry`, `department`, `job_catalogue`, `job_release`, `job_binding`), the plan spine, the MSP programme layer, the TOGAF ADM capability, the decision ladder, the tool estate, tenant asset authoring, metering and meetings. The join is internal — `job_binding` references the conveyor's own catalogue, release, capability and procedure rows and pins the release hash; there is no imported manifest and no runtime dependency on the agent platform, which remains a conversation front end over MCP. Executable rigour means TOGAF ADM, SAFe cadence and PMP artefacts are aggregates, gates and evidence under a lean profile, not documents and not a certification claim. No V1 slice is re-opened; the model is built by the T slices, with T0–T3 plus T13 as the first three months and every later job a consumer of that spine.

## Risks

- **Over-abstraction (R1)**: the v4 lesson is four `wf_*` types that served nothing. First check: P10 — no aggregate without a named procedure and a metric, and any table with zero use after one programme cycle is killed.
- **Meta-job recursion (R2)**: coach cards about coach cards; 9 of 9 katas failed in the old record. First check: closed triage/remedy sets, per-signature uniqueness, a depth cap and evidence before a kata opens.
- **LLM decision creep (R4)**: routing logic reappears in prompts. First check: the generation result type is not accepted by any transition function and each surface carries a negative test.
- **Governance theatre (R5)**: gates that cannot fail. First check: every gate ships with a negative test and a never-refused gate is flagged.
- **Release drift (R8)**: a live binding points at a superseded release. First check: an immutable release, a retired binding refusing `409 job_binding_stale`, and a run recording the release hash it used.
- **Standards cosplay (R10)**: TOGAF/SAFe in name only. First check: a lean profile with named artefacts and gates, and the first architecture project as the test.
- **Authoring injection (R17)**: an SOP, document or chat message carries instructions into a procedure or asset. First check: every source is untrusted input, every derived artefact is a draft behind a human gate, and no source can grant a tool or change a policy.
- **Meeting theatre (R20)**: minutes do not match what was decided. First check: every agenda item resolves a typed object with evidence, the outcome set is closed, quorum and the decision rule are policy, and a minute line must match a recorded position.

Sources: docs/SPEC_V2.md (introduction, §1, §2, §7, §10, §12, §14, §15.1, appendices B–C)
