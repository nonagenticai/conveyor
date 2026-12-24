---
document_id: "01a26618-09ba-721b-bcdc-7a0394f41cf2"
version: 1
title: "Decision — the agent-layer toolkit estate is reconciled and the #450 manifests are retired"
project: "_unassigned"
unit: "#1610"
category: "decision"
published_at: "2026-12-11T18:11:33.114297+00:00"
---

# Decision — the agent-layer toolkit estate is reconciled and the #450 manifests are retired

## Context

The live agent/toolkit estate had drifted from the seed. Issue #1610's measured baseline (measured 2026-12-05, re-measured at claim 2026-12-06) records: 8 live toolkits (4 published, 4 draft) against the seed's 9; `artifacts`, `billing` and `worker_management` live as drafts and unseeded; `tool_promotion` 0 rows; `tool_source` 0 rows; 3 runs `running` since 2026-11-19; `job_catalogue` 17 draft of 26. The three live-only drafts are the manifests #450 removed. Part P4 of #1610 required that `tool_promotion` and `tool_source` either carry rows or be recorded as deliberately dormant, with the live decision document as the AGEST.4 evidence; the repository ADR 0028 belongs to #1608, so this unit's decision record is the live document.

## Decision

The agent-layer toolkit estate is reconciled and its residue decided.

- The three live-only draft toolkits `artifacts`, `billing` and `worker_management` are the manifests #450 removed; they are retired by this decision. The live rows read `artifacts v1 retired`, `billing v1 retired` and `worker_management v1 retired` at deployed `62cf5bda4` (2026-12-06T15:2xZ), and `tools.retire` returned calls 0 for each.
- `tool_promotion` and `tool_source` are deliberately dormant: no toolkit is promoted by the platform and no external source is registered. No rows are invented for either table. A later consumer of platform promotion or an external source opens its own decision.
- The estate reconciliation this decision records: `toolkits.publish` applied the embedded seed's nine keys (coding/speech/transcription/image_gen/retrieval published v2; scientific and ops published v1; lean4 and webscraper created draft); the three stale runs were cancelled; all 17 draft roles were activated through their `job_activation` gates; the harness role skills are documented harness-only.

## Consequences

- Nothing depends on `tool_promotion` or `tool_source` until a toolkit needs platform promotion or an external source, and the decision is revisited then.
- The #450 residue retirement is authorised by this document. The read had selected no `created_at` while `ToolkitRow` requires it, and the handler refused a draft version with a 409, so a draft residue could not be retired until PR #1648 fixed both; the rows read retired after that rollout.
- The estate reconciliation leaves no stale running run, no uninstalled published seed toolkit and no draft role without a disposition. The repeat-cap day-window proof is carried by #1643: the guard merged 2026-12-05 and deployed 2026-12-06T05:0xZ, so its 24-hour window cannot be recorded in #1610.

## Evidence

- Issue #1610 and PR #1648 (merged 2026-12-06T09:17:03Z at `6111ca6f7230b7aebdf986b11ca750c0533775be`) record the live receipts: this decision document was published 2026-12-06T05:09:58Z and records `tool_promotion`/`tool_source` deliberately dormant; `toolkits.publish` applied the seed's nine keys; the three #450 residue rows retired live at deployed `62cf5bda4` (2026-12-06T15:2xZ); the 17 `job_activation` gates were approved by `conveyor-approver` (`decided_by_kind=human`) and `job_catalogue.list` reads 26 active, 0 draft; `runs.list {"status":"running"}` returns `[]` after the three cancellations finished 2026-12-06T05:07:47–52Z.
- The authoring standard's test `crates/actions/tests/authoring_standard.rs::a_dormancy_decision_needs_the_category_headings` (`@verify=AGEST.4`) pins the category gate: an incomplete dormancy record missing Consequences and Evidence is refused with a 409 `output_incomplete`, and the complete four-heading record publishes; its fixture carries the dormancy statement and cites this document `01a249c2-3204-708c-b3b2-ba0d36bdbec4` as the live record.
- The live title recorded by the outputs probe (2026-12-10) is "Decision — the agent-layer toolkit estate is reconciled and the #450 manifests are retired" (`docs/evidence/claims.json`).

## Links

- Issue #1610; PR #1648 (merge commit `6111ca6f7`).
- `crates/actions/tests/authoring_standard.rs` (`a_dormancy_decision_needs_the_category_headings`, `@verify=AGEST.4`).
- `docs/evidence/units/2026-12-08-certified/snapshot.json` (the #1610 and #1648 bodies as recorded).
- `docs/evidence/claims.json`.
- This document: `01a249c2-3204-708c-b3b2-ba0d36bdbec4`.

## Gap

- The original body was never committed. Its recorded identity is sha256 `e3b01f893fef4653bcbf9d629bb08f6427235ab854408d4ed0e7dd20df97a0e7`, 2570 bytes, status 200, as read at commit `9150ff2a49` and recorded 2026-12-10 (`docs/evidence/claims.json`). This body was authored 2026-12-11 from the recorded facts; it is not a recovery of those bytes.
- The record does not carry a separate alternatives discussion for this decision, so none is stated.
- The live receipts are recorded on #1610 and in PR #1648 and are live, not repo-reproducible; the repository test binds the category gate, not the live rows.
